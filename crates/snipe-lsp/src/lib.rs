//! `snipe lsp`: the language server (SR-EDITOR). It only translates
//! between the protocol and `snipe-engine` (SR-ARCHITECTURE decision 2);
//! every verdict is the engine's, so the editor never shows a result that
//! `snipe check` on the same file wouldn't (SR-EDITOR decision 3).
//!
//! Two boundaries are kept here and nowhere else:
//! - **Positions** are converted from bytes to 0-based UTF-16 only in
//!   [`position`] (SR-ARCHITECTURE decision 13).
//! - **No writes.** Fixes and formatting come back as `WorkspaceEdit`s and
//!   `TextEdit`s; the editor applies them (SR-ARCHITECTURE decision 12).
//!   Nothing in this crate opens a file for writing.
//!
//! Edits arrive as incremental changes, and each open document keeps its
//! syntax tree between them: an edit re-parses only what it touched and
//! re-runs that file's rules (SR-EDITOR decision 2, SR-ARCHITECTURE
//! decision 23). The tree is the one a fresh parse gives, so the verdict is
//! the same. A closed document's tree goes to its project's [`TreeCache`]
//! of the `[lsp] tree_cache` most recently touched closed files, and a
//! reopened file whose text is unchanged gets it back (decision 24).
//!
//! Not yet here, and why: project rules and workspace diagnostics (the
//! graph is not built), pull diagnostics. The warm-process socket of
//! SR-ARCHITECTURE decision 21 is registered by the `snipe lsp` command,
//! not here: this crate never writes a file.

pub mod card;
pub mod config;
pub mod format;
pub mod lens;
pub mod position;
pub mod uri;

use snipe_core::{Diagnostic, FixClass, Severity};
use snipe_engine::{DocumentTree, EngineOptions, FileEntry, Project, TreeCache};
use lsp_server::{Connection, ErrorCode, Message, Notification, Request, Response};
use lsp_types::notification::{
    DidChangeConfiguration, DidChangeTextDocument, DidChangeWatchedFiles, DidCloseTextDocument, DidOpenTextDocument, DidSaveTextDocument, LogMessage, Notification as _,
    PublishDiagnostics, ShowMessage,
};
use lsp_types::request::{ApplyWorkspaceEdit, CodeActionRequest, CodeLensRequest, Completion, ExecuteCommand, Formatting, HoverRequest, InlayHintRequest, RangeFormatting, Request as _};
use lsp_types::{
    ApplyWorkspaceEditParams, CodeAction, CodeActionKind, CodeActionOptions, CodeActionOrCommand, CodeActionParams, CodeActionProviderCapability, DiagnosticRelatedInformation,
    DiagnosticSeverity, DidChangeTextDocumentParams, DidCloseTextDocumentParams, DidOpenTextDocumentParams, DidSaveTextDocumentParams,
    DocumentFormattingParams, DocumentRangeFormattingParams, Hover, HoverContents, HoverParams, HoverProviderCapability, Location, LogMessageParams, MarkupContent, MarkupKind, MessageType,
    NumberOrString, OneOf, PositionEncodingKind, PublishDiagnosticsParams, Range, ServerCapabilities, ServerInfo, ShowMessageParams,
    CodeLens, CodeLensOptions, CodeLensParams, CompletionItem, CompletionItemKind, CompletionList, CompletionOptions, CompletionParams, CompletionResponse,
    CompletionTextEdit, Documentation, ExecuteCommandOptions, ExecuteCommandParams, InlayHint, InlayHintParams,
    TextDocumentSyncCapability, TextDocumentSyncKind, TextDocumentSyncOptions, TextDocumentSyncSaveOptions, TextEdit, Uri, WorkspaceEdit,
};
use position::Utf16Index;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::str::FromStr;
use std::time::Instant;

pub type Error = Box<dyn std::error::Error + Send + Sync>;

/// How much the server says through `window/logMessage` (SR-EDITOR
/// decision 7). The extension passes it as `initializationOptions.logLevel`
/// and changes it with `workspace/didChangeConfiguration`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum LogLevel {
    Error,
    Warn,
    Info,
    Debug,
}

impl LogLevel {
    /// `error`, `warn`, `info` or `debug`; anything else is `None`.
    pub fn parse(s: &str) -> Option<LogLevel> {
        match s {
            "error" => Some(LogLevel::Error),
            "warn" => Some(LogLevel::Warn),
            "info" => Some(LogLevel::Info),
            "debug" => Some(LogLevel::Debug),
            _ => None,
        }
    }

    fn of(typ: MessageType) -> LogLevel {
        match typ {
            MessageType::ERROR => LogLevel::Error,
            MessageType::WARNING => LogLevel::Warn,
            MessageType::INFO => LogLevel::Info,
            _ => LogLevel::Debug,
        }
    }
}

/// The code-action kind of "fix everything safe in this file".
pub const FIX_ALL: &str = "source.fixAll.snipe";

/// Serve LSP over stdin and stdout until the client says `exit`.
pub fn run_stdio() -> Result<(), Error> {
    let (connection, io) = Connection::stdio();
    serve(&connection)?;
    drop(connection);
    io.join()?;
    Ok(())
}

/// What the server offers.
pub fn capabilities() -> ServerCapabilities {
    ServerCapabilities {
        position_encoding: Some(PositionEncodingKind::UTF16),
        text_document_sync: Some(TextDocumentSyncCapability::Options(TextDocumentSyncOptions {
            open_close: Some(true),
            change: Some(TextDocumentSyncKind::INCREMENTAL),
            save: Some(TextDocumentSyncSaveOptions::Supported(true)),
            ..Default::default()
        })),
        code_action_provider: Some(CodeActionProviderCapability::Options(CodeActionOptions {
            code_action_kinds: Some(vec![CodeActionKind::QUICKFIX, CodeActionKind::from(FIX_ALL)]),
            resolve_provider: Some(false),
            ..Default::default()
        })),
        hover_provider: Some(HoverProviderCapability::Simple(true)),
        // W-137: a manifest's or a marker's badge, "latest" on a clean
        // dependency, a manifest's summary and its bulk fixes.
        inlay_hint_provider: Some(OneOf::Left(true)),
        code_lens_provider: Some(CodeLensOptions { resolve_provider: Some(false) }),
        execute_command_provider: Some(ExecuteCommandOptions { commands: vec![lens::APPLY_FIXES.to_owned()], ..Default::default() }),
        // W-157: snipe's own config, completed as it is typed.
        completion_provider: Some(CompletionOptions {
            trigger_characters: Some(["\"", ".", "[", "/", ":", "="].map(str::to_owned).to_vec()),
            ..Default::default()
        }),
        document_formatting_provider: format::AVAILABLE.then_some(OneOf::Left(true)),
        document_range_formatting_provider: format::AVAILABLE.then_some(OneOf::Left(true)),
        ..Default::default()
    }
}

/// Run the server on a connection: the handshake, then the message loop.
pub fn serve(connection: &Connection) -> Result<(), Error> {
    let (id, params) = connection.initialize_start()?;
    let params: lsp_types::InitializeParams = serde_json::from_value(params)?;
    let initial_level = params.initialization_options.as_ref().and_then(level_of);
    #[allow(deprecated)] // `rootUri`, for clients without workspace folders
    let mut roots: Vec<PathBuf> = params
        .workspace_folders
        .unwrap_or_default()
        .iter()
        .map(|f| f.uri.as_str().to_owned())
        .chain(params.root_uri.map(|u| u.as_str().to_owned()))
        .filter_map(|u| uri::to_path(&u))
        .map(|p| canonical(&p))
        .collect();
    roots.sort();
    roots.dedup();
    let result = lsp_types::InitializeResult {
        capabilities: capabilities(),
        server_info: Some(ServerInfo { name: "snipe".into(), version: Some(env!("CARGO_PKG_VERSION").into()) }),
    };
    connection.initialize_finish(id, serde_json::to_value(result)?)?;
    let mut server = Server::new(connection, roots);
    if let Some(level) = initial_level {
        server.level = level;
    }
    server.log_at(
        LogLevel::Info,
        format!("snipe lsp {} started: {} workspace folder(s): {}", env!("CARGO_PKG_VERSION"), server.roots.len(), server.paths(&server.roots)),
    )?;
    for msg in &connection.receiver {
        match msg {
            Message::Request(req) => {
                if connection.handle_shutdown(&req)? {
                    return Ok(());
                }
                server.request(req)?;
            }
            Message::Notification(n) if n.method == "exit" => return Ok(()),
            Message::Notification(n) => server.notification(n)?,
            Message::Response(_) => {}
        }
    }
    Ok(())
}

/// One open document and what was last found in it.
struct Doc {
    uri: Uri,
    version: i32,
    text: String,
    /// The project key and the entry `check` would give the file; `None`
    /// when `check` would not check it.
    target: Option<(PathBuf, FileEntry)>,
    /// The engine's diagnostics for `text`, in byte offsets.
    diagnostics: Vec<Diagnostic>,
    /// The syntax tree of the body, kept between edits; `None` until the
    /// document is first checked, or after an edit it cannot follow.
    tree: Option<DocumentTree>,
    /// For a plain-text config file (`.nvmrc`, `CODEOWNERS`, …: SR-LAW-3
    /// decision 10), its project-relative path: `diagnostics` are then the
    /// copies of findings its L3 files reported into it.
    text_config: Option<String>,
    /// For a config home, what the loader says of its text as typed
    /// (W-157), in byte offsets of `text`.
    config: Vec<config::Problem>,
}

impl Doc {
    /// The text the engine sees (no byte-order mark) and how far its
    /// offsets are from the editor's.
    fn body(&self) -> (&str, usize) {
        match self.text.strip_prefix('\u{feff}') {
            Some(t) => (t, '\u{feff}'.len_utf8()),
            None => (&self.text, 0),
        }
    }

    /// Apply one content change. A ranged change edits the text and the
    /// kept tree incrementally; a whole-text change, or an edit that moves
    /// the byte-order mark, drops the tree so the next check parses afresh.
    fn change(&mut self, change: lsp_types::TextDocumentContentChangeEvent) {
        let Some(range) = change.range else {
            self.text = change.text;
            self.tree = None;
            return;
        };
        let idx = Utf16Index::new(&self.text);
        let (a, b) = (idx.offset(range.start), idx.offset(range.end));
        let (start, end) = (a.min(b), a.max(b));
        let shift = self.body().1;
        self.text.replace_range(start..end, &change.text);
        let follows = start >= shift && self.body().1 == shift;
        let kept = follows && self.tree.as_mut().is_some_and(|tree| tree.edit(start - shift, end - shift, &change.text).is_ok());
        if !kept {
            self.tree = None;
        }
    }
}

struct Server<'c> {
    connection: &'c Connection,
    /// The workspace folders: where a file without a config of its own
    /// finds its project.
    roots: Vec<PathBuf>,
    docs: HashMap<String, Doc>,
    /// Loaded projects by their config folder; an `Err` is a config or
    /// rule that does not load, reported once until something changes.
    projects: HashMap<PathBuf, Result<Project, String>>,
    /// The trees of closed documents, by project key, each bounded by its
    /// project's `[lsp] tree_cache` (SR-ARCHITECTURE decision 24).
    closed: HashMap<PathBuf, TreeCache>,
    /// What `window/logMessage` carries (decision 7).
    level: LogLevel,
    /// Log lines already said since the last reload, so a keystroke never
    /// repeats one: `(file or project, line)`.
    said: HashSet<(String, String)>,
    /// What is published for each plain-text config file, by the document
    /// whose check found it: an open L3 file's copies, or the text file's
    /// own `check_text_config` (SR-EDITOR decision 2, SR-ARCHITECTURE
    /// decision 15d). A text file's diagnostics are all of these, at once.
    copies: HashMap<String, BTreeMap<String, Vec<lsp_types::Diagnostic>>>,
    /// Requests the server has sent the editor (`workspace/applyEdit`).
    sent: u32,
    /// What each project's pack search finds, for completing its config
    /// (W-157); dropped on reload.
    catalogues: HashMap<PathBuf, config::Catalogue>,
}

impl<'c> Server<'c> {
    fn new(connection: &'c Connection, roots: Vec<PathBuf>) -> Self {
        Server {
            connection,
            roots,
            docs: HashMap::new(),
            projects: HashMap::new(),
            closed: HashMap::new(),
            level: LogLevel::Info,
            said: HashSet::new(),
            copies: HashMap::new(),
            sent: 0,
            catalogues: HashMap::new(),
        }
    }

    fn send(&self, msg: impl Into<Message>) -> Result<(), Error> {
        self.connection.sender.send(msg.into()).map_err(|e| Error::from(e.to_string()))
    }

    fn notify<N: lsp_types::notification::Notification>(&self, params: N::Params) -> Result<(), Error> {
        self.send(Notification::new(N::METHOD.to_owned(), params))
    }

    fn log(&self, typ: MessageType, message: String) -> Result<(), Error> {
        if LogLevel::of(typ) > self.level {
            return Ok(());
        }
        self.notify::<LogMessage>(LogMessageParams { typ, message })
    }

    /// Log at `level`. Debug lines go as `LOG`, which the extension shows
    /// at its debug level; they hold paths, rule ids, counts and timings,
    /// never source text (decision 7). Nothing is printed: stdout is the
    /// transport.
    fn log_at(&self, level: LogLevel, message: String) -> Result<(), Error> {
        let typ = match level {
            LogLevel::Error => MessageType::ERROR,
            LogLevel::Warn => MessageType::WARNING,
            LogLevel::Info => MessageType::INFO,
            LogLevel::Debug => MessageType::LOG,
        };
        self.log(typ, message)
    }

    /// `log_at`, but once per `subject` and line until the next reload.
    fn log_once(&mut self, level: LogLevel, subject: &str, message: String) -> Result<(), Error> {
        if self.said.insert((subject.to_owned(), message.clone())) {
            self.log_at(level, message)?;
        }
        Ok(())
    }

    fn paths(&self, paths: &[PathBuf]) -> String {
        paths.iter().map(|p| p.display().to_string()).collect::<Vec<_>>().join(", ")
    }

    // ---- notifications -------------------------------------------------

    fn notification(&mut self, n: Notification) -> Result<(), Error> {
        match n.method.as_str() {
            DidOpenTextDocument::METHOD => {
                let p: DidOpenTextDocumentParams = serde_json::from_value(n.params)?;
                let d = p.text_document;
                let doc = Doc { uri: d.uri, version: d.version, text: d.text, target: None, diagnostics: vec![], tree: None, text_config: None, config: vec![] };
                let key = doc.uri.as_str().to_owned();
                self.docs.insert(key.clone(), doc);
                self.check(&key)?;
            }
            DidChangeTextDocument::METHOD => {
                let p: DidChangeTextDocumentParams = serde_json::from_value(n.params)?;
                let key = p.text_document.uri.as_str().to_owned();
                // Incremental sync: the changes apply in order.
                if let Some(doc) = self.docs.get_mut(&key) {
                    for change in p.content_changes {
                        doc.change(change);
                    }
                    doc.version = p.text_document.version;
                    // A text config file's copies come from its L3 files on
                    // disk: it is checked when saved, not per keystroke.
                    if doc.text_config.is_none() {
                        self.check(&key)?;
                    }
                }
            }
            DidSaveTextDocument::METHOD => {
                let p: DidSaveTextDocumentParams = serde_json::from_value(n.params)?;
                let path = uri::to_path(p.text_document.uri.as_str());
                if path.as_deref().is_some_and(reloads) {
                    let name = path.as_deref().map(|p| p.display().to_string()).unwrap_or_default();
                    self.reload(&format!("saved {name}"))?;
                } else {
                    self.check(p.text_document.uri.as_str())?;
                }
            }
            DidCloseTextDocument::METHOD => {
                let p: DidCloseTextDocumentParams = serde_json::from_value(n.params)?;
                if let Some(doc) = self.docs.remove(p.text_document.uri.as_str()) {
                    if let (Some((pk, _)), Some(tree)) = (&doc.target, doc.tree)
                        && let Some(cache) = self.closed.get_mut(pk)
                    {
                        cache.put(doc.uri.as_str().to_owned(), tree);
                    }
                    let key = doc.uri.as_str().to_owned();
                    // What this document found in text config files goes
                    // with it; a text file keeps what open L3 files found.
                    self.set_copies(&key, BTreeMap::new())?;
                    if self.copies.contains_key(&key) {
                        self.publish_copies(&key)?;
                    } else {
                        self.notify::<PublishDiagnostics>(PublishDiagnosticsParams { uri: doc.uri, diagnostics: vec![], version: None })?;
                    }
                }
            }
            // Config, rules or baseline changed on disk: reload live
            // (SR-EDITOR decision 1).
            DidChangeWatchedFiles::METHOD => {
                let p: lsp_types::DidChangeWatchedFilesParams = serde_json::from_value(n.params)?;
                let files: Vec<String> = p.changes.iter().filter_map(|c| uri::to_path(c.uri.as_str())).map(|f| f.display().to_string()).collect();
                self.reload(&format!("watched file changed: {}", files.join(", ")))?
            }
            // `{ "settings": { "snipe": { "logLevel": "debug" } } }`
            DidChangeConfiguration::METHOD => {
                let p: lsp_types::DidChangeConfigurationParams = serde_json::from_value(n.params)?;
                if let Some(level) = p.settings.get("snipe").and_then(level_of).filter(|l| *l != self.level) {
                    self.level = level;
                    self.log_at(LogLevel::Info, format!("log level is now {level:?}").to_lowercase())?;
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// Drop every loaded project and re-check every open document.
    fn reload(&mut self, why: &str) -> Result<(), Error> {
        self.log_at(LogLevel::Info, format!("reloading projects: {why}"))?;
        self.projects.clear();
        self.catalogues.clear();
        self.said.clear();
        let mut keys: Vec<String> = self.docs.keys().cloned().collect();
        keys.sort();
        for k in keys {
            self.check(&k)?;
        }
        Ok(())
    }

    /// The project that governs `path`, loaded once.
    fn project_for(&mut self, path: &Path) -> Result<Option<PathBuf>, Error> {
        let dir = path.parent().unwrap_or(path);
        // With no config above the file, the workspace folder is the
        // project, as `snipe check` run there would see it.
        let found =
            snipe_config::find_config(dir).and_then(|c| match self.roots.iter().filter(|r| path.starts_with(r)).max_by_key(|r| r.components().count()) {
                Some(root) if c.files.is_empty() => snipe_config::find_config(root),
                _ => Ok(c),
            });
        let config = match found {
            Ok(c) => c,
            Err(e) => {
                let subject = path.display().to_string();
                if self.said.insert((subject.clone(), format!("show {e}"))) {
                    self.notify::<ShowMessage>(ShowMessageParams { typ: MessageType::ERROR, message: format!("snipe: {e}") })?;
                }
                self.log_once(LogLevel::Error, &subject, format!("snipe: no project for {subject}: {e}"))?;
                return Ok(None);
            }
        };
        let key = config.config_dir().to_path_buf();
        if !self.projects.contains_key(&key) {
            // The editor reads no cache and writes none.
            // A person's editor: the `local` profile unless SNIPE_PROFILE says
            // otherwise (SR-CONFIG decision 10).
            let options = EngineOptions { no_cache: true, profile_surface: Some(("local", "LSP")), ..EngineOptions::from_env() };
            let loaded = Project::from_config(config, options).map_err(|e| e.to_string());
            match &loaded {
                Ok(p) => {
                    // A reload keeps the closed trees, under the bound the
                    // config gives now.
                    let bound = p.config.lsp_tree_cache();
                    self.closed.entry(key.clone()).or_insert_with(|| TreeCache::new(bound)).set_capacity(bound);
                    for w in &p.warnings {
                        self.log(MessageType::WARNING, format!("snipe: {w}"))?;
                    }
                }
                Err(e) => {
                    self.notify::<ShowMessage>(ShowMessageParams { typ: MessageType::ERROR, message: format!("snipe: {e}") })?;
                }
            }
            match &loaded {
                Ok(p) => self.log_at(
                    LogLevel::Info,
                    format!("project {} loaded: config {}, {} rule(s) compiled", key.display(), p.config.config_dir().display(), p.compiled.len()),
                )?,
                Err(e) => self.log_at(LogLevel::Error, format!("project {} failed to load: {e}", key.display()))?,
            }
            self.projects.insert(key.clone(), loaded);
        }
        Ok(matches!(self.projects.get(&key), Some(Ok(_))).then_some(key))
    }

    /// Re-check one open document and publish what it finds.
    fn check(&mut self, key: &str) -> Result<(), Error> {
        let started = Instant::now();
        let Some(doc) = self.docs.get(key) else { return Ok(()) };
        // A config home: what the loader says of the text as typed (W-157).
        let problems = match uri::to_path(key).map(|p| canonical(&p)) {
            Some(path) if is_config_text(&path, &doc.text) => config_problems(&path, &doc.text),
            _ => vec![],
        };
        // Why a file gets nothing, when it does: said once per file per
        // reload, never per keystroke (decision 7).
        let mut why_not: Option<String> = None;
        let target = match uri::to_path(doc.uri.as_str()) {
            Some(path) => {
                let path = canonical(&path);
                match self.project_for(&path)? {
                    Some(pk) => match &self.projects[&pk] {
                        Ok(project) => {
                            let entry = project.entry_for(&path);
                            if entry.is_none() {
                                why_not = Some(if snipe_core::Language::from_path(&path).is_none() {
                                    "its language is not one snipe covers".to_owned()
                                } else if !project.config.is_included(&path) {
                                    "it is outside the project's `include` or matched by `exclude`".to_owned()
                                } else {
                                    "its language is not enabled for it in `languages`".to_owned()
                                });
                            } else {
                                self.log_once(LogLevel::Info, &pk.display().to_string(), format!("{} is checked by project {}", path.display(), pk.display()))?;
                            }
                            entry.map(|e| (pk, e))
                        }
                        Err(e) => {
                            why_not = Some(format!("its project {} failed to load: {e}", pk.display()));
                            None
                        }
                    },
                    None => {
                        why_not = Some("its config does not load (see the error above)".to_owned());
                        None
                    }
                }
            }
            None => {
                why_not = Some("it is not a file: URI".to_owned());
                None
            }
        };
        if target.is_none()
            && let Some(path) = uri::to_path(key).map(|p| canonical(&p))
            && snipe_core::is_text_config(&path.to_string_lossy())
        {
            return self.check_text_config(key, &path);
        }
        if let Some(reason) = why_not {
            let name = uri::to_path(key).map_or_else(|| key.to_owned(), |p| p.display().to_string());
            self.log_once(LogLevel::Info, &name, format!("no diagnostics for {name}: {reason}"))?;
        }
        let doc = self.docs.get_mut(key).expect("an open document");
        let project = target.as_ref().and_then(|(pk, _)| self.projects[pk].as_ref().ok());
        let diagnostics = match (&target, project) {
            (Some((pk, entry)), Some(project)) => {
                // The kept tree when it is of this text and language; the
                // engine checks that too, so a stale tree never shows. A
                // document just reopened takes its tree from the closed
                // files' cache.
                let kept = doc.tree.take().or_else(|| self.closed.get_mut(pk).and_then(|c| c.take(key)));
                let body = doc.body().0;
                let tree = match kept {
                    Some(t) if t.language() == entry.language && t.text() == body => t,
                    _ => DocumentTree::new(entry.language, body),
                };
                let d = project.check_document_tree(entry, &tree);
                doc.tree = Some(tree);
                d
            }
            _ => {
                doc.tree = None;
                vec![]
            }
        };
        // A finding's copy in a text config file is published on that file
        // (SR-ARCHITECTURE decision 15d), never here.
        let (copies, diagnostics): (Vec<Diagnostic>, Vec<Diagnostic>) = diagnostics
            .into_iter()
            .partition(|d| target.as_ref().is_some_and(|(_, e)| e.rel != d.file) && snipe_core::is_text_config(&d.file));
        let copies = project.map(|p| copies_by_uri(p.root(), &copies)).unwrap_or_default();
        let mut lsp = to_lsp(doc, target.as_ref().map(|t| &t.1), project, &diagnostics);
        let idx = Utf16Index::new(&doc.text);
        lsp.extend(problems.iter().map(|p| problem_diagnostic(p, idx.range(p.start, p.end))));
        doc.config = problems;
        let params = PublishDiagnosticsParams { uri: doc.uri.clone(), diagnostics: lsp, version: Some(doc.version) };
        let summary = format!(
            "check {}: {} rule(s), {} diagnostic(s), {} ms",
            uri::to_path(key).map_or_else(|| key.to_owned(), |p| p.display().to_string()),
            project.map_or(0, |p| p.compiled.len()),
            diagnostics.len(),
            started.elapsed().as_millis()
        );
        let lang = target.as_ref().map_or("-".to_owned(), |t| format!("{:?}", t.1.language));
        doc.target = target;
        doc.diagnostics = diagnostics;
        self.notify::<PublishDiagnostics>(params)?;
        self.set_copies(key, copies)?;
        self.log_at(LogLevel::Debug, format!("{summary} ({lang})"))
    }

    /// Check an open plain-text config file: the copies its project's L3
    /// files report into it, as they are on disk (`check_text_config`).
    fn check_text_config(&mut self, key: &str, path: &Path) -> Result<(), Error> {
        let pk = self.project_for(path)?;
        let project = pk.as_ref().and_then(|pk| self.projects[pk].as_ref().ok());
        let found = project.map(|p| p.check_text_config(path)).unwrap_or_default();
        let lsp = project.map(|p| copies_by_uri(p.root(), &found)).unwrap_or_default().into_values().flatten().collect();
        let rel = project.map(|p| snipe_core::normalize_path(path.strip_prefix(p.root()).unwrap_or(path)));
        self.log_at(LogLevel::Debug, format!("check {}: {} finding(s) copied in from its L3 files", path.display(), found.len()))?;
        if let Some(doc) = self.docs.get_mut(key) {
            doc.target = None;
            doc.tree = None;
            doc.text_config = rel;
            doc.diagnostics = found;
        }
        let mine = self.copies.entry(key.to_owned()).or_default();
        mine.insert(key.to_owned(), lsp);
        self.publish_copies(key)
    }

    /// Replace what `from` found in text config files with `found`, by the
    /// text file's URI, and republish every text file that changes.
    fn set_copies(&mut self, from: &str, found: BTreeMap<String, Vec<lsp_types::Diagnostic>>) -> Result<(), Error> {
        let mut touched: Vec<String> = Vec::new();
        for (uri, by) in self.copies.iter_mut() {
            if uri != from && !found.contains_key(uri) && by.remove(from).is_some() {
                touched.push(uri.clone());
            }
        }
        for (uri, d) in found {
            let by = self.copies.entry(uri.clone()).or_default();
            if by.get(from) != Some(&d) {
                by.insert(from.to_owned(), d);
                touched.push(uri);
            }
        }
        touched.sort();
        touched.dedup();
        for uri in touched {
            self.publish_copies(&uri)?;
        }
        self.copies.retain(|_, by| !by.is_empty());
        Ok(())
    }

    /// Publish everything found for one text config file, once each.
    fn publish_copies(&self, uri_key: &str) -> Result<(), Error> {
        let Ok(uri) = Uri::from_str(uri_key) else { return Ok(()) };
        let mut all: Vec<lsp_types::Diagnostic> = Vec::new();
        for d in self.copies.get(uri_key).into_iter().flat_map(|by| by.values().flatten()) {
            if !all.iter().any(|a| a.range == d.range && a.code == d.code && a.message == d.message) {
                all.push(d.clone());
            }
        }
        let version = self.docs.get(uri_key).map(|d| d.version);
        self.notify::<PublishDiagnostics>(PublishDiagnosticsParams { uri, diagnostics: all, version })
    }

    // ---- requests ------------------------------------------------------

    fn request(&mut self, req: Request) -> Result<(), Error> {
        let id = req.id.clone();
        let method = req.method.clone();
        let file = req.params.pointer("/textDocument/uri").and_then(|u| u.as_str()).and_then(uri::to_path).map(|p| p.display().to_string());
        let result = match req.method.as_str() {
            CodeActionRequest::METHOD => serde_json::from_value(req.params).map(|p| serde_json::to_value(self.code_actions(p))),
            HoverRequest::METHOD => serde_json::from_value(req.params).map(|p: HoverParams| {
                let card = self.hover(p.clone());
                serde_json::to_value(card.or_else(|| self.config_hover(p)))
            }),
            Completion::METHOD => serde_json::from_value(req.params).map(|p| serde_json::to_value(self.completion(p))),
            InlayHintRequest::METHOD => serde_json::from_value(req.params).map(|p| serde_json::to_value(self.inlay_hints(p))),
            CodeLensRequest::METHOD => serde_json::from_value(req.params).map(|p| serde_json::to_value(self.code_lenses(p))),
            ExecuteCommand::METHOD => match serde_json::from_value(req.params) {
                Ok(p) => {
                    self.execute_command(p)?;
                    Ok(Ok(serde_json::Value::Null))
                }
                Err(e) => Err(e),
            },
            Formatting::METHOD if format::AVAILABLE => serde_json::from_value(req.params).map(|p| serde_json::to_value(self.formatting(p))),
            RangeFormatting::METHOD if format::AVAILABLE => serde_json::from_value(req.params).map(|p| serde_json::to_value(self.range_formatting(p))),
            m => {
                self.log_at(LogLevel::Warn, format!("request `{m}` is not handled by snipe lsp"))?;
                return self.send(Response::new_err(id, ErrorCode::MethodNotFound as i32, format!("snipe lsp does not handle `{m}`")));
            }
        };
        match result {
            Ok(Ok(v)) => {
                if v.is_null() || v.as_array().is_some_and(Vec::is_empty) {
                    self.log_at(LogLevel::Debug, format!("{method} {}: nothing to return", file.as_deref().unwrap_or("-")))?;
                }
                self.send(Response::new_ok(id, v))
            }
            Ok(Err(e)) | Err(e) => {
                self.log_at(LogLevel::Error, format!("request `{method}` for {} failed: {e}", file.as_deref().unwrap_or("-")))?;
                self.send(Response::new_err(id, ErrorCode::InvalidParams as i32, e.to_string()))
            }
        }
    }

    fn project_of<'a>(&'a self, doc: &'a Doc) -> Option<(&'a Project, &'a FileEntry)> {
        let (pk, entry) = doc.target.as_ref()?;
        self.projects.get(pk)?.as_ref().ok().map(|p| (p, entry))
    }

    /// Quick fixes for the `auto` and `suggest` diagnostics under the
    /// range, and "fix all" for the file. Every fix is a `WorkspaceEdit`;
    /// the server writes nothing (SR-ARCHITECTURE decision 12).
    fn code_actions(&self, p: CodeActionParams) -> Vec<CodeActionOrCommand> {
        let Some(doc) = self.docs.get(p.text_document.uri.as_str()) else { return vec![] };
        let wanted =
            |kind: &str| p.context.only.as_ref().is_none_or(|only| only.iter().any(|o| kind == o.as_str() || kind.starts_with(&format!("{}.", o.as_str()))));
        let idx = Utf16Index::new(&doc.text);
        let shift = doc.body().1;
        let (start, end) = (idx.offset(p.range.start).saturating_sub(shift), idx.offset(p.range.end).saturating_sub(shift));
        let own = |d: &&Diagnostic| match &doc.target {
            Some((_, e)) => e.rel == d.file,
            None => doc.text_config.as_deref() == Some(d.file.as_str()),
        };
        let mut out = Vec::new();
        // A config error's "did you mean" (W-157): its offsets are of the
        // whole text, the loader's.
        if wanted(CodeActionKind::QUICKFIX.as_str()) {
            let (rs, re) = (idx.offset(p.range.start), idx.offset(p.range.end));
            for pr in doc.config.iter().filter(|pr| pr.start <= re && pr.end >= rs) {
                if let Some((s, e, near)) = config::fix(&doc.text, pr) {
                    out.push(CodeActionOrCommand::CodeAction(CodeAction {
                        title: format!("Change to `{near}`"),
                        kind: Some(CodeActionKind::QUICKFIX),
                        diagnostics: Some(vec![problem_diagnostic(pr, idx.range(pr.start, pr.end))]),
                        edit: Some(workspace_edit(&doc.uri, vec![TextEdit { range: idx.range(s, e), new_text: near }])),
                        is_preferred: Some(true),
                        ..Default::default()
                    }));
                }
            }
        }
        if wanted(CodeActionKind::QUICKFIX.as_str()) {
            for d in doc.diagnostics.iter().filter(own) {
                let fixable = matches!(d.fix, FixClass::Auto | FixClass::Suggest) && (!d.edits.is_empty() || !d.files.is_empty() || !d.choices.is_empty());
                if !fixable || d.start_byte > end || d.end_byte < start {
                    continue;
                }
                let lsp_edits = |edits: &[snipe_core::TextEdit]| -> Vec<TextEdit> {
                    edits.iter().map(|e| TextEdit { range: idx.range(e.start + shift, e.end + shift), new_text: e.text.clone() }).collect()
                };
                let diagnostics = Some(vec![lsp_diagnostic(d, idx.range(d.start_byte + shift, d.end_byte + shift))]);
                // A multi-file fix is one `WorkspaceEdit` over every file it
                // edits, chosen as a quick fix, never applied on save
                // (SR-MULTI-FILE-FIXES decisions 1 and 2.5).
                if d.is_multi_file() {
                    let Some((project, _)) = self.project_of(doc) else { continue };
                    let sets: Vec<(String, &[snipe_core::TextEdit], &[snipe_core::FileEdit])> = if d.choices.is_empty() {
                        vec![(String::new(), &d.edits[..], &d.files[..])]
                    } else {
                        d.choices.iter().map(|c| (format!(": {}", c.label), &c.edits[..], &c.files[..])).collect()
                    };
                    for (label, own_edits, files) in sets {
                        let Some(mut edit) = self.multi_file_edit(project.root(), files) else { continue };
                        if !own_edits.is_empty() {
                            edit.entry(doc.uri.clone()).or_default().extend(lsp_edits(own_edits));
                        }
                        let n = edit.len();
                        out.push(CodeActionOrCommand::CodeAction(CodeAction {
                            title: format!("Fix {}{label} in {n} files (check the result)", d.rule),
                            kind: Some(CodeActionKind::QUICKFIX),
                            diagnostics: diagnostics.clone(),
                            edit: Some(WorkspaceEdit { changes: Some(edit), ..Default::default() }),
                            is_preferred: Some(false),
                            ..Default::default()
                        }));
                    }
                    continue;
                }
                if d.edits.is_empty() {
                    // One quick fix per labelled choice; the default one is
                    // preferred (SR-LAW-4 decision 4).
                    for c in &d.choices {
                        out.push(CodeActionOrCommand::CodeAction(CodeAction {
                            title: format!("Fix {}: {} (suggested; check the result)", d.rule, c.label),
                            kind: Some(CodeActionKind::QUICKFIX),
                            diagnostics: diagnostics.clone(),
                            edit: Some(workspace_edit(&doc.uri, lsp_edits(&c.edits))),
                            is_preferred: Some(c.default),
                            ..Default::default()
                        }));
                    }
                    continue;
                }
                let unsafe_note = if d.fix == FixClass::Suggest { " (suggested; check the result)" } else { "" };
                out.push(CodeActionOrCommand::CodeAction(CodeAction {
                    title: format!("Fix {}{unsafe_note}", d.rule),
                    kind: Some(CodeActionKind::QUICKFIX),
                    diagnostics,
                    edit: Some(workspace_edit(&doc.uri, lsp_edits(&d.edits))),
                    is_preferred: Some(d.fix == FixClass::Auto),
                    ..Default::default()
                }));
            }
        }
        // "Fix all" only when it was asked for, or when the file has an
        // `auto` fix to offer.
        let any_auto = doc.diagnostics.iter().filter(own).any(|d| d.fix == FixClass::Auto && !d.edits.is_empty());
        let asked = p.context.only.is_some() && wanted(FIX_ALL);
        if (asked || (p.context.only.is_none() && any_auto))
            && let Some((project, entry)) = self.project_of(doc)
        {
            let body = doc.body().0;
            // Save: a rule whose `on_edit` is `false` waits for `snipe fix`
            // (SR-LAW-4 decision 12); its quick fix is still offered above.
            let fixed = project.fix_source_on_edit(&entry.rel, entry.language, body);
            if fixed.changed() {
                let edit = TextEdit { range: idx.range(shift, doc.text.len()), new_text: fixed.fixed };
                out.push(CodeActionOrCommand::CodeAction(CodeAction {
                    title: "Fix all auto-fixable snipe problems".into(),
                    kind: Some(CodeActionKind::from(FIX_ALL)),
                    edit: Some(workspace_edit(&doc.uri, vec![edit])),
                    ..Default::default()
                }));
            }
        }
        out
    }

    /// A multi-file fix's edits in other files as LSP edits, by file. The
    /// edits are over each file's text on disk: `None` when a file is open
    /// with other text, or the fix removes a byte-order mark, which an
    /// editor's text does not hold.
    #[allow(clippy::mutable_key_type)]
    fn multi_file_edit(&self, root: &std::path::Path, files: &[snipe_core::FileEdit]) -> Option<HashMap<Uri, Vec<TextEdit>>> {
        let mut out: HashMap<Uri, Vec<TextEdit>> = HashMap::new();
        for f in files {
            if f.strip_bom {
                return None;
            }
            let abs = root.join(&f.path);
            let disk = std::fs::read_to_string(&abs).ok()?;
            let disk = disk.strip_prefix('\u{feff}').map(str::to_owned).unwrap_or(disk);
            let uri_text = uri::from_path(&abs);
            if let Some(open) = self.docs.get(uri_text.as_str())
                && open.body().0 != disk
            {
                return None;
            }
            let idx = Utf16Index::new(&disk);
            let uri: Uri = uri_text.parse().ok()?;
            out.entry(uri).or_default().extend(f.edits.iter().map(|e| TextEdit { range: idx.range(e.start, e.end), new_text: e.text.clone() }));
        }
        Some(out)
    }

    /// What the rule of each diagnostic under the cursor requires.
    fn hover(&self, p: HoverParams) -> Option<Hover> {
        let at = &p.text_document_position_params;
        let doc = self.docs.get(at.text_document.uri.as_str())?;
        let idx = Utf16Index::new(&doc.text);
        let offset = idx.offset(at.position).saturating_sub(doc.body().1);
        let project = self.project_of(doc).map(|(p, _)| p);
        let language = doc.target.as_ref().map(|(_, e)| e.language);
        let body = doc.body().0;
        let mut seen = BTreeMap::new();
        for d in doc.diagnostics.iter().filter(|d| owns(doc, d)) {
            if d.start_byte <= offset && offset <= d.end_byte {
                // The card (W-137): title and chips, why, the example, meta.
                seen.entry(d.rule.clone()).or_insert_with(|| {
                    let data = match project {
                        Some(p) => data_in(p, d, Some(body)),
                        None => card::data(&card::Facts { diagnostic: d, rel: &d.file, baseline: false, as_of: None, rule: None }),
                    };
                    let rule = project.and_then(|p| p.rules.get(&d.rule)).map(|r| &*r.rule);
                    card::card(d, &data, rule, language, fix_preview(body, d))
                });
            }
        }
        if seen.is_empty() {
            return None;
        }
        let value = seen.into_values().collect::<Vec<_>>().join("\n\n---\n\n");
        Some(Hover { contents: HoverContents::Markup(MarkupContent { kind: MarkupKind::Markdown, value }), range: None })
    }

    /// What the project of a config finds installed, built once per
    /// project and `extends` (W-157). The config is the text as typed when
    /// it loads, else the one on disk, else the defaults.
    fn catalogue_for(&mut self, path: &Path, text: &str) -> &config::Catalogue {
        let dir = path.parent().unwrap_or(path);
        let config = snipe_config::find_config_with(dir, path, text)
            .or_else(|_| snipe_config::find_config(dir))
            .unwrap_or_else(|_| snipe_config::Config::defaults(dir.to_path_buf()));
        let key = config.config_dir().to_path_buf();
        if self.catalogues.get(&key).is_none_or(|c| c.extends != config.extends()) {
            let search = snipe_engine::pack_search(&config, &EngineOptions::from_env());
            let project = self.projects.get(&key).and_then(|p| p.as_ref().ok());
            let cat = config::catalogue(&config, &search, project);
            let _ = self.log_at(
                LogLevel::Debug,
                format!("config completions for {}: {} rule(s), {} preset(s), {} pack(s) not installed", key.display(), cat.rules.len(), cat.presets.len(), cat.missing.len()),
            );
            self.catalogues.insert(key.clone(), cat);
        }
        &self.catalogues[&key]
    }

    /// Completions in a config home (W-157): keys and values from the
    /// schema, rule ids, presets, scopes and options from the packs.
    fn completion(&mut self, p: CompletionParams) -> Option<CompletionResponse> {
        let at = &p.text_document_position;
        let key = at.text_document.uri.as_str();
        let path = canonical(&uri::to_path(key)?);
        let home = config::home(&path)?;
        let doc = self.docs.get(key)?;
        let text = doc.text.clone();
        let uri = doc.uri.clone();
        let idx = Utf16Index::new(&text);
        let offset = idx.offset(at.position);
        let cat = self.catalogue_for(&path, &text);
        let (place, items) = config::complete(&text, offset, home, cat)?;
        let _ = uri;
        let range = idx.range(place.token.0, place.token.1);
        let items = items
            .into_iter()
            .enumerate()
            .map(|(i, it)| CompletionItem {
                label: it.label.clone(),
                kind: Some(match it.kind {
                    config::Kind::Key => CompletionItemKind::PROPERTY,
                    config::Kind::Table => CompletionItemKind::MODULE,
                    config::Kind::Rule => CompletionItemKind::REFERENCE,
                    config::Kind::Preset => CompletionItemKind::MODULE,
                    config::Kind::Value => CompletionItemKind::ENUM_MEMBER,
                    config::Kind::Note => CompletionItemKind::TEXT,
                }),
                detail: it.detail,
                documentation: it.doc.map(|d| Documentation::MarkupContent(MarkupContent { kind: MarkupKind::Markdown, value: d })),
                sort_text: Some(format!("{i:05}")),
                filter_text: Some(it.label),
                text_edit: Some(CompletionTextEdit::Edit(TextEdit { range, new_text: it.insert })),
                ..Default::default()
            })
            .collect();
        Some(CompletionResponse::List(CompletionList { is_incomplete: false, items }))
    }

    /// In a config home with no finding under the cursor: a rule id's
    /// card, a preset's pack, a key's description (W-157).
    fn config_hover(&mut self, p: HoverParams) -> Option<Hover> {
        let at = &p.text_document_position_params;
        let key = at.text_document.uri.as_str();
        let path = canonical(&uri::to_path(key)?);
        let home = config::home(&path)?;
        let text = self.docs.get(key)?.text.clone();
        let idx = Utf16Index::new(&text);
        let offset = idx.offset(at.position);
        let cat = self.catalogue_for(&path, &text);
        let (value, (s, e)) = config::hover(&text, offset, home, cat)?;
        Some(Hover { contents: HoverContents::Markup(MarkupContent { kind: MarkupKind::Markdown, value }), range: Some(idx.range(s, e)) })
    }

    /// Each own diagnostic of a document: its range in the editor and its
    /// `data` (W-137).
    fn shown<'a>(&'a self, doc: &'a Doc) -> Vec<(Range, serde_json::Value, &'a Diagnostic)> {
        let idx = Utf16Index::new(&doc.text);
        let shift = doc.body().1;
        let project = self.project_of(doc).map(|(p, _)| p);
        doc.diagnostics
            .iter()
            .filter(|d| owns(doc, d))
            .map(|d| {
                let data = match project {
                    Some(p) => data_in(p, d, Some(doc.body().0)),
                    None => card::data(&card::Facts { diagnostic: d, rel: &d.file, baseline: false, as_of: None, rule: None }),
                };
                (idx.range(d.start_byte + shift, d.end_byte + shift), data, d)
            })
            .collect()
    }

    /// The clean dependencies of a manifest document, from the committed
    /// snapshot (read, never written).
    fn clean(&self, doc: &Doc, shown: &[(Range, serde_json::Value, &Diagnostic)]) -> Vec<lens::Clean> {
        let Some((project, entry)) = self.project_of(doc) else { return vec![] };
        if !card::is_manifest(&entry.rel) {
            return vec![];
        }
        let Ok(snapshot) = std::fs::read_to_string(project.root().join(".snipe/deps-snapshot.json")) else { return vec![] };
        let flagged: Vec<u32> = shown.iter().map(|(r, ..)| r.start.line).collect();
        lens::clean_dependencies(&entry.rel, &doc.text, &snapshot, &flagged)
    }

    fn inlay_hints(&self, p: InlayHintParams) -> Vec<InlayHint> {
        let Some(doc) = self.docs.get(p.text_document.uri.as_str()) else { return vec![] };
        let shown = self.shown(doc);
        let clean = self.clean(doc, &shown);
        let list: Vec<lens::Shown<'_>> = shown.iter().map(|(range, data, d)| lens::Shown { range: *range, data, message: &d.message }).collect();
        lens::inlay_hints(&doc.text, &list, &clean, p.range)
    }

    fn code_lenses(&self, p: CodeLensParams) -> Vec<CodeLens> {
        let Some(doc) = self.docs.get(p.text_document.uri.as_str()) else { return vec![] };
        let Some(rel) = doc.target.as_ref().map(|(_, e)| e.rel.as_str()).or(doc.text_config.as_deref()) else { return vec![] };
        let shown = self.shown(doc);
        let clean = self.clean(doc, &shown).len();
        let list: Vec<lens::Shown<'_>> = shown.iter().map(|(range, data, d)| lens::Shown { range: *range, data, message: &d.message }).collect();
        lens::code_lenses(rel, doc.uri.as_str(), &list, clean)
    }

    /// `snipe.applyFixes [uri, kinds, grades]`: every fix of those kinds
    /// in the file, as one `workspace/applyEdit` the editor applies (the
    /// server still writes nothing). Overlapping fixes after the first are
    /// left for the next run.
    fn execute_command(&mut self, p: ExecuteCommandParams) -> Result<(), Error> {
        if p.command != lens::APPLY_FIXES {
            return self.log_at(LogLevel::Warn, format!("command `{}` is not one snipe lsp runs", p.command));
        }
        let arg = |i: usize| p.arguments.get(i).cloned().unwrap_or_default();
        let strings = |v: serde_json::Value| -> Vec<String> { v.as_array().into_iter().flatten().filter_map(|s| s.as_str().map(str::to_owned)).collect() };
        let (uri_key, kinds, grades) = (arg(0).as_str().unwrap_or_default().to_owned(), strings(arg(1)), strings(arg(2)));
        let Some(doc) = self.docs.get(&uri_key) else { return Ok(()) };
        let idx = Utf16Index::new(&doc.text);
        let shift = doc.body().1;
        let mut edits: Vec<&snipe_core::TextEdit> =
            self.shown(doc).into_iter().filter(|(_, data, _)| lens::wanted(data, &kinds, &grades)).flat_map(|(_, _, d)| d.edits.iter()).collect();
        edits.sort_by_key(|e| (e.start, e.end));
        let mut kept: Vec<TextEdit> = Vec::new();
        let mut last_end = 0;
        for e in edits {
            if !kept.is_empty() && e.start < last_end {
                continue;
            }
            last_end = e.end;
            kept.push(TextEdit { range: idx.range(e.start + shift, e.end + shift), new_text: e.text.clone() });
        }
        if kept.is_empty() {
            return Ok(());
        }
        let n = kept.len();
        let params = ApplyWorkspaceEditParams { label: Some(format!("snipe: {} fix(es)", n)), edit: workspace_edit(&doc.uri, kept) };
        self.sent += 1;
        let id = lsp_server::RequestId::from(format!("snipe-apply-{}", self.sent));
        self.log_at(LogLevel::Info, format!("applyFixes {}: {n} edit(s) of {}", uri_key, kinds.join(", ")))?;
        self.send(Request::new(id, ApplyWorkspaceEdit::METHOD.to_owned(), params))
    }

    /// The whole document, formatted, as one edit.
    fn formatting(&self, p: DocumentFormattingParams) -> Option<Vec<TextEdit>> {
        let doc = self.docs.get(p.text_document.uri.as_str())?;
        let (project, entry) = self.project_of(doc)?;
        let (body, shift) = doc.body();
        let formatted = format::format_document(project, entry, body)?;
        let idx = Utf16Index::new(&doc.text);
        Some(if formatted == body { vec![] } else { vec![TextEdit { range: idx.range(shift, doc.text.len()), new_text: formatted }] })
    }

    /// The selection's lines, formatted: the edits of the whole document's
    /// formatting that touch them (SR-FORMATTER decision 8).
    fn range_formatting(&self, p: DocumentRangeFormattingParams) -> Option<Vec<TextEdit>> {
        let doc = self.docs.get(p.text_document.uri.as_str())?;
        let (project, entry) = self.project_of(doc)?;
        let (body, shift) = doc.body();
        let formatted = format::format_document(project, entry, body)?;
        let idx = Utf16Index::new(&doc.text);
        let (start, end) = (idx.offset(p.range.start).saturating_sub(shift).min(body.len()), idx.offset(p.range.end).saturating_sub(shift).min(body.len()));
        let first = body[..start].matches('\n').count();
        let mut last = body[..end].matches('\n').count();
        // A selection that ends at the start of a line does not take it.
        if end > start && body[..end].ends_with('\n') {
            last -= 1;
        }
        let edits = format::range_edits(body, &formatted, first, last.max(first));
        Some(edits.into_iter().map(|(a, b, new_text)| TextEdit { range: idx.range(a + shift, b + shift), new_text }).collect())
    }
}

/// The engine's diagnostics as LSP's. A diagnostic of another file
/// (`snipe/no-rules` names the config) is shown at the top of this
/// one and points at where it belongs.
fn to_lsp(doc: &Doc, entry: Option<&FileEntry>, project: Option<&Project>, diagnostics: &[Diagnostic]) -> Vec<lsp_types::Diagnostic> {
    let idx = Utf16Index::new(&doc.text);
    let shift = doc.body().1;
    let root = project.map(Project::root);
    diagnostics
        .iter()
        .map(|d| {
            let own = entry.is_some_and(|e| e.rel == d.file);
            let mut out = lsp_diagnostic(d, if own { idx.range(d.start_byte + shift, d.end_byte + shift) } else { Range::default() });
            if let Some(p) = project {
                out.data = Some(data_in(p, d, own.then(|| doc.body().0)));
            }
            if !own && let Some(root) = root {
                let path = root.join(&d.file);
                let line = d.start.line.saturating_sub(1);
                let at = lsp_types::Position { line, character: d.start.column.saturating_sub(1) };
                if let Ok(uri) = Uri::from_str(&uri::from_path(&path)) {
                    out.related_information =
                        Some(vec![DiagnosticRelatedInformation { location: Location { uri, range: Range { start: at, end: at } }, message: d.file.clone() }]);
                }
            }
            out
        })
        .collect()
}

/// `logLevel` in an options object, when it is one of the four.
fn level_of(v: &serde_json::Value) -> Option<LogLevel> {
    v.get("logLevel").and_then(|l| l.as_str()).and_then(LogLevel::parse)
}

/// Whether a file is a config home that configures snipe, or could: a
/// `snipe.toml` always, a `pyproject.toml` or `package.json` that
/// mentions it (SR-CONFIG decision 1).
fn is_config_text(path: &Path, text: &str) -> bool {
    match config::home(path) {
        Some(snipe_config::Home::SnipeToml) => true,
        Some(snipe_config::Home::Pyproject) => text.contains("snipe"),
        Some(snipe_config::Home::PackageJson) => text.contains("\"snipe\""),
        None => false,
    }
}

/// What the loader says of a config's text as typed (W-157, SR-EDITOR
/// decision 9): the run's own load — the config, the packs its `extends`
/// names, the rules and options it sets — with this one file's text.
fn config_problems(path: &Path, text: &str) -> Vec<config::Problem> {
    let Some(dir) = path.parent() else { return vec![] };
    let here = |file: Option<&Path>| file.is_none_or(|f| f == path);
    let from_config = |e: &snipe_config::ConfigError| {
        if here(e.file.as_deref()) { config::problem(text, &e.message, None, true) } else { config::problem(text, &e.to_string(), None, true) }
    };
    let config = match snipe_config::find_config_with(dir, path, text) {
        Ok(c) => c,
        Err(e) => return vec![from_config(&e)],
    };
    if !config.files.iter().any(|f| f.path == path) {
        return vec![];
    }
    let options = EngineOptions { no_cache: true, profile_surface: Some(("local", "LSP")), ..EngineOptions::from_env() };
    match Project::from_config(config, options) {
        Ok(p) => p.warnings.iter().filter(|w| config::names_here(text, w)).map(|w| config::problem(text, w, None, false)).collect(),
        Err(snipe_engine::EngineError::Config(e)) => vec![from_config(&e)],
        Err(snipe_engine::EngineError::Load(list)) => list
            .iter()
            .map(|e| if here(e.file.as_deref()) { config::problem(text, &e.message, e.line, true) } else { config::problem(text, &e.to_string(), None, true) })
            .collect(),
        Err(snipe_engine::EngineError::Usage(m)) => vec![config::problem(text, &m, None, true)],
    }
}

/// A config problem as the editor shows it.
fn problem_diagnostic(p: &config::Problem, range: Range) -> lsp_types::Diagnostic {
    lsp_types::Diagnostic {
        range,
        severity: Some(if p.error { DiagnosticSeverity::ERROR } else { DiagnosticSeverity::WARNING }),
        source: Some("snipe config".into()),
        message: p.message.clone(),
        data: Some(serde_json::json!({ "kind": "code", "view": "code", "title": if p.error { "Config error" } else { "Config warning" }, "fix": if p.suggestion.is_some() { "suggest" } else { "manual" } })),
        ..Default::default()
    }
}

/// Saving these changes what every file's verdict may be.
fn reloads(path: &Path) -> bool {
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or_default();
    matches!(name, "snipe.toml" | "pyproject.toml" | "package.json" | ".editorconfig")
        || path.components().any(|c| c.as_os_str() == ".snipe")
        || (name.ends_with(".md") && path.components().any(|c| c.as_os_str() == "rules"))
}

/// The path as discovery sees it (symlinks resolved), for a file that may
/// not exist yet.
fn canonical(path: &Path) -> PathBuf {
    if let Ok(p) = std::fs::canonicalize(path) {
        return p;
    }
    match (path.parent().and_then(|d| std::fs::canonicalize(d).ok()), path.file_name()) {
        (Some(dir), Some(name)) => dir.join(name),
        _ => path.to_path_buf(),
    }
}

/// The copies of findings in text config files, as LSP diagnostics by the
/// text file's URI, their ranges taken from the file on disk, the text the
/// engine read (SR-ARCHITECTURE decision 15d).
fn copies_by_uri(root: &Path, copies: &[Diagnostic]) -> BTreeMap<String, Vec<lsp_types::Diagnostic>> {
    let mut out: BTreeMap<String, Vec<lsp_types::Diagnostic>> = BTreeMap::new();
    for d in copies {
        let path = root.join(&d.file);
        let range = match std::fs::read_to_string(&path) {
            Ok(text) => Utf16Index::new(&text).range(d.start_byte, d.end_byte),
            Err(_) => Range {
                start: lsp_types::Position { line: d.start.line.saturating_sub(1), character: d.start.column.saturating_sub(1) },
                end: lsp_types::Position { line: d.end.line.saturating_sub(1), character: d.end.column.saturating_sub(1) },
            },
        };
        out.entry(uri::from_path(&canonical(&path))).or_default().push(lsp_diagnostic(d, range));
    }
    out
}

/// Whether a diagnostic is the document's own: of its file, or a copy in
/// the plain-text config file it is (SR-EDITOR decision 2a).
fn owns(doc: &Doc, d: &Diagnostic) -> bool {
    match &doc.target {
        Some((_, e)) => e.rel == d.file,
        None => doc.text_config.as_deref() == Some(d.file.as_str()),
    }
}

fn lsp_diagnostic(d: &Diagnostic, range: Range) -> lsp_types::Diagnostic {
    lsp_types::Diagnostic {
        range,
        severity: Some(match d.severity {
            Severity::Error => DiagnosticSeverity::ERROR,
            Severity::Warn => DiagnosticSeverity::WARNING,
            Severity::Info => DiagnosticSeverity::INFORMATION,
        }),
        code: Some(NumberOrString::String(d.rule.clone())),
        source: Some("snipe".into()),
        message: d.message.clone(),
        // The one `data` shape (W-137, SR-EDITOR decision 8); `to_lsp` adds
        // what only the project knows: the baseline and the as-of date.
        data: Some(card::data(&card::Facts { diagnostic: d, rel: &d.file, baseline: false, as_of: None, rule: None })),
        ..Default::default()
    }
}

fn workspace_edit(uri: &Uri, edits: Vec<TextEdit>) -> WorkspaceEdit {
    WorkspaceEdit { changes: Some(HashMap::from([(uri.clone(), edits)])), ..Default::default() }
}

/// A diagnostic's `data` with what its project knows: whether the baseline
/// or a `.snipeignore` line holds it, the as-of date a due date is
/// counted from, its rule file. `text` is the diagnostic's file's, when the
/// document is that file (an unsaved buffer); otherwise the disk's is read.
fn data_in(project: &Project, d: &Diagnostic, text: Option<&str>) -> serde_json::Value {
    let baseline = project.baselines.rules.get(&d.rule).is_some_and(|b| b.find(&d.file, None).is_some_and(|e| e.count > 0));
    let as_of = project.as_of().date.map(snipe_engine::Date::days);
    let rule = project.rules.get(&d.rule).map(|r| &*r.rule);
    let mut data = card::data(&card::Facts { diagnostic: d, rel: &d.file, baseline, as_of, rule });
    // Shown as a baseline finding is (SR-EDITOR decision 8, SR-BASELINE
    // decision 12).
    if project.snipeignore_holds(&d.rule, &d.file, d.start.line, text)
        && let Some(o) = data.as_object_mut()
    {
        o.insert("ignored".into(), serde_json::Value::Bool(true));
    }
    data
}

/// The line a fix changes, before and after, when every edit of it lies on
/// the diagnostic's own line: the card's "before → after".
fn fix_preview(body: &str, d: &Diagnostic) -> Option<(String, String)> {
    if d.fix == FixClass::Manual || d.edits.is_empty() || d.start_byte > body.len() {
        return None;
    }
    let start = body[..d.start_byte].rfind('\n').map_or(0, |i| i + 1);
    let end = body[d.start_byte..].find('\n').map_or(body.len(), |i| d.start_byte + i);
    if d.edits.iter().any(|e| e.start < start || e.end > end || e.start > e.end) {
        return None;
    }
    let mut after = body[start..end].to_owned();
    let mut edits: Vec<_> = d.edits.iter().collect();
    edits.sort_by_key(|e| std::cmp::Reverse(e.start));
    for e in edits {
        after.replace_range(e.start - start..e.end - start, &e.text);
    }
    Some((body[start..end].to_owned(), after))
}

// The server's own unit tests write a fixture repo, so they live outside
// `src/`, which `tests/server.rs` checks has no write path.
#[cfg(test)]
#[path = "../tests/unit/tree_cache.rs"]
mod tests;

#[cfg(test)]
#[path = "../tests/unit/logging.rs"]
mod log_tests;

#[cfg(test)]
#[path = "../tests/unit/config.rs"]
mod config_tests;
