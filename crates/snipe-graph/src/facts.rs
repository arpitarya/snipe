//! Per-file facts (SR-MODULE-GRAPH decision 5): what one file declares,
//! exports, imports and references, read once from its syntax tree and
//! semantic model. Facts depend on the file's text alone, so they are
//! cached by content; linking them is the graph's job.

use snipe_core::Language;
use std::collections::BTreeSet;
use snipe_semantic::{Imported, SemanticModel, SymbolKind};
use serde::{Deserialize, Serialize};
use tree_sitter::Node;

/// A byte range.
pub type Span = (usize, usize);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum FactLang {
    Js,
    Python,
    Css,
    Html,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum DeclKind {
    Function,
    Class,
    Variable,
    Type,
    Interface,
    Enum,
    Namespace,
}

impl DeclKind {
    pub fn name(self) -> &'static str {
        match self {
            DeclKind::Function => "function",
            DeclKind::Class => "class",
            DeclKind::Variable => "variable",
            DeclKind::Type => "type",
            DeclKind::Interface => "interface",
            DeclKind::Enum => "enum",
            DeclKind::Namespace => "namespace",
        }
    }

    pub fn parse(s: &str) -> Option<DeclKind> {
        Some(match s {
            "function" => DeclKind::Function,
            "class" => DeclKind::Class,
            "variable" => DeclKind::Variable,
            "type" => DeclKind::Type,
            "interface" => DeclKind::Interface,
            "enum" => DeclKind::Enum,
            "namespace" => DeclKind::Namespace,
            _ => return None,
        })
    }
}

/// A top-level declaration.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Decl {
    pub name: String,
    pub kind: DeclKind,
    /// The declaring identifier.
    pub span: Span,
    /// Whole lines to delete to remove it, when its statement declares
    /// nothing else.
    pub stmt: Option<Span>,
    /// `export ` before a declaration, to strip it.
    pub export_kw: Option<Span>,
    /// Exported by name in an `export { … }` list: deleting the
    /// declaration would leave that list naming nothing.
    pub listed_export: bool,
    /// Reads of it in its own file (exports of it excluded).
    pub local_uses: Vec<Span>,
    /// `public`, `keep` (JSDoc `@public` / `@keep`, `# snipe: keep`).
    pub tags: Vec<String>,
    /// Decorator names, without `@` or arguments (`app.get`).
    pub decorators: Vec<String>,
    /// An in-code deprecation marker and its message.
    pub deprecated: Option<String>,
}

/// One exported name.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExportFact {
    /// `default`, `*` for `export * from`.
    pub name: String,
    /// The top-level declaration it exports.
    pub local: Option<String>,
    /// A re-export: the module it comes from…
    pub source: Option<String>,
    /// …and the name there (`*`: the whole module).
    pub imported: Option<String>,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ImportKind {
    Named(String),
    Default,
    Namespace,
    /// Python `import a.b`.
    Module,
    /// Python `from m import *`.
    Star,
    SideEffect,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Member {
    pub name: String,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImportFact {
    pub source: String,
    pub kind: ImportKind,
    pub local: Option<String>,
    pub span: Span,
    /// Reads of the local binding.
    pub uses: Vec<Span>,
    /// `ns.x` member reads of the binding; `None` when the binding itself
    /// is passed around, so every member counts as used.
    pub members: Option<Vec<Member>>,
    pub type_only: bool,
    /// Python: inside a guard that makes Pylint ignore an import failure —
    /// `try … except ImportError` (or a base of it), `if TYPE_CHECKING:`,
    /// `if sys.version_info …:` (W-185).
    #[serde(default)]
    pub guarded: bool,
    /// Python: in the `if TYPE_CHECKING:` branch, erased at run time.
    #[serde(default)]
    pub type_checking: bool,
    /// Python: the whole import statement (`from m import a, b`), which
    /// every name of it shares.
    #[serde(default)]
    pub stmt: Span,
}

/// How a JS/TS file names a module (the `node/` import rules).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum SpecForm {
    /// `import … from "x"`, `import "x"`, `import x = require("x")`.
    Import,
    /// `export … from "x"`.
    Export,
    /// `import("x")` with a literal.
    Dynamic,
    /// `require("x")` with a literal.
    Require,
}

impl SpecForm {
    pub fn parse(s: &str) -> Option<SpecForm> {
        Some(match s {
            "import" => SpecForm::Import,
            "export" => SpecForm::Export,
            "dynamic" => SpecForm::Dynamic,
            "require" => SpecForm::Require,
            _ => return None,
        })
    }
}

/// One module specifier written in a JS/TS file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Specifier {
    pub spec: String,
    /// The string literal.
    pub span: Span,
    pub form: SpecForm,
    /// `import type` / `export type`: erased at build time.
    pub type_only: bool,
}

/// `import("x")`, `require("x")`, `importlib.import_module("x")`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DynamicImport {
    pub spec: String,
    /// `spec` is only the static prefix of a template.
    pub prefix: bool,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CssClass {
    pub name: String,
    pub span: Span,
    /// The whole rule, when its only selector is this class.
    pub rule: Option<Span>,
}

/// A Python class: its name and the bases it names (W-185).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PyClass {
    pub name: String,
    /// The class name.
    pub span: Span,
    /// Declared at the module's top level, so another file can import it.
    pub top: bool,
    /// Each base as written, dotted (`Base`, `pkg.mod.Base`; a subscript
    /// `Generic[T]` is `Generic`). Keyword arguments, calls and `*bases`
    /// are not bases the graph can follow.
    pub bases: Vec<String>,
    /// `metaclass=` as written, dotted (W-205).
    pub metaclass: Option<String>,
    /// The class's decorators, each as written without `@` and arguments
    /// (`dataclass`, `typing.final`) (W-205).
    pub decorators: Vec<String>,
    /// The functions its body defines, in order (W-205): what a subclass in
    /// another file overrides, calls or inherits.
    pub methods: Vec<PyMethod>,
    /// A base is something the graph cannot follow: a call, a `*bases`, a
    /// subscript of anything but a name (W-205 step 2). A rule that needs
    /// the whole ancestry stays silent.
    #[serde(default)]
    pub opaque: bool,
    /// The bases written subscripted (`Generic` for `Generic[T]`), each
    /// also in `bases` (W-205 step 2).
    #[serde(default)]
    pub subscripted: Vec<String>,
    /// The names the class body assigns at class level (`RED = 1`,
    /// `x: int = 0`, `a, b = …`), in order (W-205 step 2): an enum's
    /// members, the attributes a subclass inherits.
    #[serde(default)]
    pub assigns: Vec<String>,
}

/// A method of a [`PyClass`] (W-205, SR-PY-INFERENCE decision 8).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PyMethod {
    pub name: String,
    pub is_async: bool,
    /// Each decorator as written without `@` and arguments
    /// (`staticmethod`, `abc.abstractmethod`, `typing.final`).
    pub decorators: Vec<String>,
    pub params: Vec<PyParam>,
    /// The attributes the method assigns on its first parameter
    /// (`self.x = …`), outside nested functions and classes, sorted
    /// (W-205 step 2).
    #[serde(default)]
    pub self_stores: Vec<String>,
}

/// One parameter of a [`PyMethod`], in order.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PyParam {
    /// The name; `*` for a bare keyword-only marker, `/` for the
    /// positional-only marker.
    pub name: String,
    pub kind: PyParamKind,
    pub default: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PyParamKind {
    /// Before `/`.
    PositionalOnly,
    Positional,
    /// After `*` or `*args`.
    KeywordOnly,
    /// `*args`.
    VarPositional,
    /// `**kwargs`.
    VarKeyword,
    /// A bare `*` or `/`.
    Marker,
}

/// What the Python queries read about one file beyond its imports and
/// declarations (W-185, SR-PROJECT-GRAPH decision 12).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PyFacts {
    /// Every name bound at the module's top level, sorted: declarations,
    /// imports, loop and `with` targets, `global` writes from functions.
    pub names: Vec<String>,
    /// The names a literal `__all__` lists.
    pub all: Option<Vec<String>>,
    /// `__all__` has a part that is not a literal.
    pub all_dynamic: bool,
    /// The module may bind names the facts cannot see: it defines
    /// `__getattr__` or `__path__`, or reads `globals()` / `vars()`.
    pub open: bool,
    /// The file changes `sys.path` (or calls `site.addsitedir`), so what
    /// its imports name is not what the project's roots say.
    pub path_hack: bool,
    /// Names the file reads that no binding of it explains — read only
    /// for a file with a `from m import *`, empty otherwise.
    pub free: Vec<String>,
    pub classes: Vec<PyClass>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileFacts {
    pub lang: Option<FactLang>,
    pub decls: Vec<Decl>,
    pub exports: Vec<ExportFact>,
    pub imports: Vec<ImportFact>,
    pub dynamic_imports: Vec<DynamicImport>,
    /// Why the module is `dynamic` (SR-MODULE-GRAPH decision 4).
    pub dynamic: Option<String>,
    /// Python: the module sets `__all__`.
    pub python_all: bool,
    /// Python: `if __name__ == "__main__":`.
    pub is_main: bool,
    pub css_classes: Vec<CssClass>,
    /// A stylesheet's CSS Modules facts: local classes, `composes`, exports
    /// (W-63). Read for every `.css` and `.scss` file; whether the file is a
    /// module is the graph's question, by name and `[css] modules`.
    pub module: Option<crate::modules::ModuleFacts>,
    /// Words that may name a CSS class (strings, attribute values).
    pub class_tokens: Vec<String>,
    /// Static prefixes of built class names (`btn-${x}`).
    pub class_prefixes: Vec<String>,
    /// HTML `<script src>` / `<link href>` targets.
    pub links: Vec<String>,
    /// JS/TS: every module specifier, in source order.
    pub specifiers: Vec<Specifier>,
    /// JS/TS: the name the default export goes by in its own file — the
    /// declaration's name, the identifier it exports, the first argument of
    /// the call it wraps (`export default connect(Foo)` is `Foo`).
    #[serde(default)]
    pub default_name: Option<String>,
    /// Python: what the cross-file Python queries read (W-185).
    #[serde(default)]
    pub py: Option<PyFacts>,
    /// JS/TS: the words of every static JSX `className` / `class` string
    /// (W-199, `sheets.rs`).
    #[serde(default)]
    pub class_uses: Vec<ClassUse>,
    /// A stylesheet's imports, custom properties and `var()` reads (W-199).
    #[serde(default)]
    pub sheet: Option<crate::sheets::SheetFacts>,
    /// JS and HTML: every `--name` written in the file, which may set a
    /// custom property at run time (W-199).
    #[serde(default)]
    pub props_set: Vec<String>,
    /// HTML: styles the graph cannot read: an inline `<style>` or a
    /// `<link>` to another host (W-199).
    #[serde(default)]
    pub markup_opaque: bool,
}

/// A class written in a static string of a JSX `className` (or `class`)
/// attribute (W-199).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClassUse {
    pub name: String,
    /// The word, in the file.
    pub span: Span,
}

/// The facts of one file, or `None` for a language the graph doesn't read.
pub fn extract(language: Language, text: &str) -> Option<FileFacts> {
    let lang = if language.is_js_family() {
        FactLang::Js
    } else {
        match language {
            Language::Python => FactLang::Python,
            Language::Css | Language::Scss => FactLang::Css,
            Language::Html => FactLang::Html,
            _ => return None,
        }
    };
    let root = snipe_lang::parse(language, text);
    let node = root.root().get_inner_node();
    let mut f = FileFacts { lang: Some(lang), ..Default::default() };
    match lang {
        FactLang::Js | FactLang::Python => {
            let model = snipe_semantic::build(language, &root, text)?;
            Extractor { text, root: node, m: &model, f: &mut f, python: lang == FactLang::Python }.run();
            if lang == FactLang::Js {
                jsx_classes(node, text, &mut f);
                f.props_set = custom_names(text);
            }
        }
        FactLang::Css => {
            css(node, text, &mut f);
            f.module = Some(crate::modules::scan(text, language == Language::Scss));
            f.sheet = Some(crate::sheets::scan(text, language == Language::Scss));
        }
        FactLang::Html => {
            html(text, &mut f);
            f.props_set = custom_names(text);
        }
    }
    f.class_tokens.sort();
    f.class_tokens.dedup();
    f.class_prefixes.sort();
    f.class_prefixes.dedup();
    Some(f)
}

fn named_children<'t>(n: Node<'t>) -> Vec<Node<'t>> {
    let mut c = n.walk();
    n.named_children(&mut c).collect()
}

fn children<'t>(n: Node<'t>) -> Vec<Node<'t>> {
    let mut c = n.walk();
    n.children(&mut c).collect()
}

/// Extend a range to whole lines when only whitespace surrounds it.
fn full_lines(text: &str, s: usize, e: usize) -> Span {
    let ls = text[..s].rfind('\n').map(|i| i + 1).unwrap_or(0);
    let start = if text[ls..s].trim().is_empty() { ls } else { s };
    let le = text[e..].find('\n').map(|i| e + i + 1).unwrap_or(text.len());
    let end = if text[e..le].trim().is_empty() { le } else { e };
    (start, end)
}

fn line_of(text: &str, at: usize) -> usize {
    text[..at.min(text.len())].matches('\n').count()
}

fn push_tokens(f: &mut FileFacts, s: &str) {
    for t in s.split(|c: char| c.is_whitespace()) {
        let t = t.trim_matches(|c: char| matches!(c, '.' | ',' | ';'));
        if t.is_empty() || t.len() > 100 {
            continue;
        }
        if t.ends_with('-') || t.ends_with('_') {
            f.class_prefixes.push(t.to_owned());
        }
        f.class_tokens.push(t.to_owned());
    }
}

/// How a read of a binding names a member other than by `.name`.
enum Computed {
    No,
    Named(String, Span),
    Names(Vec<(String, Span)>),
    /// A computed name, a rest pattern: the binding may be read in full.
    Escapes,
}

struct Extractor<'a> {
    text: &'a str,
    root: Node<'a>,
    m: &'a SemanticModel,
    f: &'a mut FileFacts,
    python: bool,
}

impl<'a> Extractor<'a> {
    fn t(&self, n: Node<'_>) -> &'a str {
        &self.text[n.byte_range()]
    }

    /// The top-level statement containing a byte offset.
    fn top_level(&self, at: usize) -> Option<Node<'a>> {
        let mut n = self.root.descendant_for_byte_range(at, at)?;
        while let Some(p) = n.parent() {
            if p.id() == self.root.id() {
                return Some(n);
            }
            n = p;
        }
        None
    }

    /// Export statements that only list names (`export { a }`): reads in
    /// them are the export itself, not a use.
    fn export_clauses(&self) -> Vec<Span> {
        named_children(self.root)
            .into_iter()
            .filter(|n| {
                n.kind() == "export_statement" && n.child_by_field_name("declaration").is_none() && n.child_by_field_name("value").is_none()
            })
            .map(|n| (n.start_byte(), n.end_byte()))
            .collect()
    }

    fn reads(&self, id: usize, skip: &[Span]) -> Vec<Span> {
        let s = &self.m.symbols[id];
        let mut out: Vec<Span> = s
            .refs
            .iter()
            .map(|&r| &self.m.references[r])
            .filter(|r| r.read || r.type_only)
            .filter(|r| !skip.iter().any(|(a, b)| *a <= r.start && r.end <= *b))
            .map(|r| (r.start, r.end))
            .collect();
        out.sort();
        out.dedup();
        out
    }

    fn run(mut self) {
        let skip = if self.python { Vec::new() } else { self.export_clauses() };
        self.decls(&skip);
        self.exports();
        self.imports(&skip);
        if !self.python {
            self.augmentations();
        }
        self.walk(self.root);
        if self.python {
            self.py_facts();
            for n in named_children(self.root) {
                match n.kind() {
                    "if_statement" => {
                        let c = n.child_by_field_name("condition").map(|c| self.t(c)).unwrap_or_default();
                        if c.contains("__name__") && c.contains("__main__") {
                            self.f.is_main = true;
                        }
                    }
                    "expression_statement" => {
                        if let Some(a) = n.named_child(0)
                            && matches!(a.kind(), "assignment" | "augmented_assignment")
                            && a.child_by_field_name("left").is_some_and(|l| self.t(l) == "__all__")
                        {
                            self.f.python_all = true;
                        }
                    }
                    "function_definition" if n.child_by_field_name("name").is_some_and(|x| self.t(x) == "__getattr__") => {
                        self.f.dynamic = Some("the module defines `__getattr__`".into());
                    }
                    _ => {}
                }
            }
        }
    }

    fn decls(&mut self, skip: &[Span]) {
        let module_syms: Vec<usize> = (0..self.m.symbols.len()).filter(|&i| self.m.symbols[i].scope == 0).collect();
        for &id in &module_syms {
            let s = &self.m.symbols[id];
            let kind = match s.kind {
                SymbolKind::Function => DeclKind::Function,
                SymbolKind::Class => DeclKind::Class,
                SymbolKind::Var | SymbolKind::Let | SymbolKind::Const | SymbolKind::Variable => DeclKind::Variable,
                SymbolKind::Interface => DeclKind::Interface,
                SymbolKind::TypeAlias => DeclKind::Type,
                SymbolKind::Enum => DeclKind::Enum,
                SymbolKind::Namespace => DeclKind::Namespace,
                _ => continue,
            };
            if self.python && s.name.starts_with("__") && s.name.ends_with("__") {
                continue;
            }
            let Some(&span) = s.decls.first() else { continue };
            let stmt_node = self.top_level(span.0);
            let mut decl = Decl {
                name: s.name.clone(),
                kind,
                span,
                stmt: None,
                export_kw: None,
                listed_export: self.m.exports.iter().any(|e| e.local == Some(id) && e.source.is_none() && !(e.start <= span.0 && span.1 <= e.end)),
                local_uses: self.reads(id, skip),
                tags: Vec::new(),
                decorators: Vec::new(),
                deprecated: None,
            };
            if let Some(stmt) = stmt_node {
                let (a, b) = (stmt.start_byte(), stmt.end_byte());
                // Removable only when it declares nothing else, once.
                let others = module_syms.iter().filter(|&&o| self.m.symbols[o].decls.iter().any(|d| a <= d.0 && d.1 <= b)).count();
                if others == 1 && s.decls.len() == 1 {
                    decl.stmt = Some(full_lines(self.text, a, b));
                }
                if stmt.kind() == "export_statement"
                    && let Some(d) = stmt.child_by_field_name("declaration")
                    && !children(stmt).iter().any(|c| c.kind() == "default")
                    && let Some(kw) = children(stmt).into_iter().find(|c| c.kind() == "export")
                {
                    decl.export_kw = Some((kw.start_byte(), d.start_byte()));
                }
                self.markers(stmt, &mut decl);
            }
            self.f.decls.push(decl);
        }
        self.f.decls.sort_by_key(|d| d.span);
    }

    /// Keep tags, decorators and deprecation markers of a statement.
    fn markers(&self, stmt: Node<'_>, decl: &mut Decl) {
        let stmt_line = line_of(self.text, stmt.start_byte());
        let mut comments = Vec::new();
        if let Some(p) = stmt.prev_named_sibling()
            && p.kind() == "comment"
            && line_of(self.text, p.end_byte()) + 1 >= stmt_line
        {
            comments.push(self.t(p));
        }
        if let Some(nx) = stmt.next_named_sibling()
            && nx.kind() == "comment"
            && line_of(self.text, nx.start_byte()) == line_of(self.text, stmt.end_byte())
        {
            comments.push(self.t(nx));
        }
        // A trailing comment on the statement's first line (`def f():  # …`).
        let ls = self.text[..stmt.start_byte()].rfind('\n').map(|i| i + 1).unwrap_or(0);
        let le = self.text[stmt.start_byte()..].find('\n').map(|i| stmt.start_byte() + i).unwrap_or(self.text.len());
        let first_line = &self.text[ls..le];
        if let Some(i) = first_line.find(if self.python { '#' } else { '/' }) {
            comments.push(&first_line[i..]);
        }
        for c in comments {
            if c.contains("@public") {
                decl.tags.push("public".into());
            }
            if c.contains("@keep") || c.contains("snipe: keep") {
                decl.tags.push("keep".into());
            }
            if !self.python {
                // Biome's visibility tags (W-199): a tag, not a prefix of a longer one.
                for (tag, name) in [("@private", "private"), ("@package", "package")] {
                    if jsdoc_tag(c, tag) {
                        decl.tags.push(name.into());
                    }
                }
            }
            if let Some(i) = c.find("@deprecated") {
                let rest = &c[i + "@deprecated".len()..];
                let line = rest.lines().next().unwrap_or_default();
                decl.deprecated = Some(line.trim().trim_end_matches("*/").trim().to_owned());
            }
        }
        let mut holders = vec![stmt];
        holders.extend(stmt.child_by_field_name("declaration"));
        holders.extend(stmt.child_by_field_name("definition"));
        for h in holders {
            for d in children(h).into_iter().filter(|c| c.kind() == "decorator") {
                let Some(e) = d.named_child(0) else { continue };
                let (name, call) = if matches!(e.kind(), "call_expression" | "call") {
                    (e.child_by_field_name("function").map(|f| self.t(f)).unwrap_or_default(), Some(e))
                } else {
                    (self.t(e), None)
                };
                let name: String = name.split_whitespace().collect();
                if name.rsplit('.').next() == Some("deprecated") {
                    let msg = call
                        .and_then(|c| c.child_by_field_name("arguments"))
                        .and_then(|a| a.named_child(0))
                        .map(|s| self.t(s).trim_matches(|c| c == '"' || c == '\'').to_owned())
                        .unwrap_or_default();
                    decl.deprecated = Some(msg);
                }
                decl.decorators.push(name);
            }
        }
        decl.tags.sort();
        decl.tags.dedup();
    }

    fn imported_name(i: &Imported) -> String {
        match i {
            Imported::Named(x) => x.clone(),
            Imported::Default => "default".into(),
            _ => "*".into(),
        }
    }

    fn exports(&mut self) {
        let tops = named_children(self.root);
        for e in &self.m.exports {
            let mut fact = ExportFact { name: e.name.clone(), local: None, source: None, imported: None, span: (e.start, e.end) };
            if let Some(src) = &e.source {
                fact.source = Some(src.clone());
                fact.imported = Some(if e.name == "*" { "*".into() } else { self.reexported_name(&tops, e.start, &e.name) });
            } else if let Some(id) = e.local {
                let s = &self.m.symbols[id];
                if s.kind == SymbolKind::Import {
                    if let Some(imp) = self.m.import_of(id) {
                        fact.source = Some(imp.source.clone());
                        fact.imported = Some(Self::imported_name(&imp.imported));
                    }
                } else if s.scope == 0 {
                    fact.local = Some(s.name.clone());
                }
            }
            self.f.exports.push(fact);
        }
        // Only a module with a default export has a name to read.
        if !self.python && self.f.exports.iter().any(|e| e.name == "default") {
            self.f.default_name = self.default_name_of(&tops);
        }
    }

    /// The name of the default export in its own file (`FileFacts::default_name`).
    fn default_name_of(&self, tops: &[Node<'_>]) -> Option<String> {
        for top in tops.iter().filter(|n| n.kind() == "export_statement") {
            let kids = children(*top);
            if kids.iter().any(|c| c.kind() == "default") {
                let value = top.child_by_field_name("value").or_else(|| top.child_by_field_name("declaration"))?;
                return self.value_name(value, 0);
            }
            // `export { x as default }`
            for clause in kids.iter().filter(|c| c.kind() == "export_clause") {
                for spec in named_children(*clause) {
                    let (Some(name), Some(alias)) = (spec.child_by_field_name("name"), spec.child_by_field_name("alias")) else { continue };
                    if self.t(alias) == "default" && top.child_by_field_name("source").is_none() {
                        return Some(self.t(name).to_owned());
                    }
                }
            }
        }
        None
    }

    /// What an exported value is called: its own name, or the thing it wraps.
    fn value_name(&self, n: Node<'_>, depth: usize) -> Option<String> {
        if depth > 8 {
            return None;
        }
        match n.kind() {
            "identifier" => Some(self.t(n).to_owned()),
            "function_declaration" | "generator_function_declaration" | "class_declaration" | "abstract_class_declaration" => n.child_by_field_name("name").map(|x| self.t(x).to_owned()),
            "call_expression" => {
                let first = n.child_by_field_name("arguments")?.named_child(0)?;
                self.value_name(first, depth + 1)
            }
            "assignment_expression" => n.child_by_field_name("left").filter(|l| l.kind() == "identifier").map(|l| self.t(l).to_owned()),
            _ => None,
        }
    }

    /// The source-side name of `export { x as name } from`.
    fn reexported_name(&self, tops: &[Node<'_>], start: usize, name: &str) -> String {
        // `start` is the statement's or, for one specifier, inside it.
        let Some(stmt) = tops.iter().find(|n| n.start_byte() <= start && start < n.end_byte()) else { return name.to_owned() };
        for c in named_children(*stmt) {
            match c.kind() {
                "export_clause" => {
                    for spec in named_children(c) {
                        let Some(n) = spec.child_by_field_name("name") else { continue };
                        let alias = spec.child_by_field_name("alias").unwrap_or(n);
                        // `unquote` is for a string name (`export { "a b" as x }`):
                        // on an identifier it would strip the letters.
                        let text = |x: Node<'_>| if x.kind() == "string" { unquote(self.t(x)) } else { self.t(x).to_owned() };
                        if text(alias) == name {
                            return text(n);
                        }
                    }
                }
                "namespace_export" => return "*".into(),
                _ => {}
            }
        }
        name.to_owned()
    }

    fn imports(&mut self, skip: &[Span]) {
        for i in &self.m.imports {
            let kind = match &i.imported {
                Imported::Named(x) => ImportKind::Named(x.clone()),
                Imported::Default => ImportKind::Default,
                Imported::Namespace => ImportKind::Namespace,
                Imported::Module => ImportKind::Module,
                Imported::Star => ImportKind::Star,
                Imported::SideEffect => ImportKind::SideEffect,
            };
            let local = i.local.map(|id| self.m.symbols[id].name.clone());
            let uses = i.local.map(|id| self.reads(id, skip)).unwrap_or_default();
            let expected: Vec<String> = match (&kind, &local) {
                (ImportKind::Module, Some(l)) if self.python => {
                    let parts: Vec<&str> = i.source.split('.').collect();
                    if parts.len() > 1 && parts[0] == l { parts[1..].iter().map(|s| s.to_string()).collect() } else { Vec::new() }
                }
                _ => Vec::new(),
            };
            let members = if local.is_some() { self.members(&uses, &expected) } else { Some(Vec::new()) };
            let (guarded, type_checking, stmt) = if self.python { self.import_context(i.start, i.end) } else { (false, false, (i.start, i.end)) };
            self.f.imports.push(ImportFact { source: i.source.clone(), kind, local, span: (i.start, i.end), uses, members, type_only: i.type_only, guarded, type_checking, stmt });
        }
    }

    /// Whether a Python import sits in a guard Pylint ignores an import
    /// failure under (`guarded`), and in an `if TYPE_CHECKING:` branch
    /// (`type_checking`), and the statement that holds it.
    fn import_context(&self, start: usize, end: usize) -> (bool, bool, Span) {
        let (mut guarded, mut type_checking, mut stmt) = (false, false, (start, end));
        let Some(mut child) = self.root.descendant_for_byte_range(start, end) else { return (false, false, stmt) };
        while let Some(parent) = child.parent() {
            match parent.kind() {
                "import_statement" | "import_from_statement" | "future_import_statement" => stmt = (parent.start_byte(), parent.end_byte()),
                "try_statement" if parent.child_by_field_name("body").is_some_and(|b| b.id() == child.id()) => {
                    guarded |= named_children(parent).into_iter().any(|h| {
                        if !matches!(h.kind(), "except_clause" | "except_group_clause") {
                            return false;
                        }
                        let kids = named_children(h);
                        let head_end = kids.last().filter(|b| b.kind() == "block").map_or(h.end_byte(), |b| b.start_byte());
                        let head = &self.text[h.start_byte()..head_end];
                        let words: Vec<&str> = head.split(|c: char| !c.is_alphanumeric() && c != '_').filter(|w| !w.is_empty() && *w != "except" && *w != "as").collect();
                        // A bare `except:` has no words.
                        words.is_empty() || words.iter().any(|w| matches!(*w, "ImportError" | "ModuleNotFoundError" | "Exception" | "BaseException"))
                    });
                }
                "if_statement" if !matches!(child.kind(), "else_clause" | "elif_clause") => {
                    let cond = parent.child_by_field_name("condition").map(|c| self.t(c)).unwrap_or_default();
                    let is_type_checking = cond == "TYPE_CHECKING" || cond.ends_with(".TYPE_CHECKING");
                    if is_type_checking || cond.contains("sys.version_info") || cond.contains("sys.platform") {
                        guarded = true;
                    }
                    type_checking |= is_type_checking && parent.child_by_field_name("consequence").is_some_and(|c| c.id() == child.id());
                }
                _ => {}
            }
            child = parent;
        }
        (guarded, type_checking, stmt)
    }

    /// The Python queries' facts (SR-PROJECT-GRAPH decision 12).
    fn py_facts(&mut self) {
        let m = self.m;
        let names: Vec<String> = m.scopes[0].bindings.keys().cloned().collect();
        let mut free: BTreeSet<String> = m.references.iter().filter(|r| r.read && r.symbol.is_none()).map(|r| r.name.clone()).collect();
        if let Some(all) = &m.py_all {
            // A name in `__all__` is a use of it.
            free.extend(all.iter().cloned());
        }
        let open = names.iter().any(|n| n == "__getattr__" || n == "__path__") || free.contains("globals") || free.contains("vars");
        let mut classes = Vec::new();
        for s in m.symbols.iter().filter(|s| s.kind == SymbolKind::Class) {
            let Some(&span) = s.decls.first() else { continue };
            let Some(def) = self.root.descendant_for_byte_range(span.0, span.1).and_then(|n| n.parent()).filter(|p| p.kind() == "class_definition") else { continue };
            let mut bases = Vec::new();
            let mut subscripted = Vec::new();
            let mut opaque = false;
            if let Some(list) = def.child_by_field_name("superclasses") {
                for b in named_children(list) {
                    match b.kind() {
                        "identifier" | "attribute" => bases.push(self.t(b).split_whitespace().collect()),
                        "subscript" => match b.child_by_field_name("value").filter(|v| matches!(v.kind(), "identifier" | "attribute")) {
                            Some(v) => {
                                let name: String = self.t(v).split_whitespace().collect();
                                subscripted.push(name.clone());
                                bases.push(name);
                            }
                            None => opaque = true,
                        },
                        "keyword_argument" | "comment" => {}
                        _ => opaque = true,
                    }
                }
            }
            let metaclass = def.child_by_field_name("superclasses").and_then(|list| {
                named_children(list)
                    .into_iter()
                    .filter(|k| k.kind() == "keyword_argument")
                    .find(|k| k.child_by_field_name("name").is_some_and(|n| self.t(n) == "metaclass"))
                    .and_then(|k| k.child_by_field_name("value"))
                    .filter(|v| matches!(v.kind(), "identifier" | "attribute"))
                    .map(|v| self.t(v).split_whitespace().collect())
            });
            let decorators = self.py_decorators(def);
            let mut methods = Vec::new();
            let mut assigns = Vec::new();
            if let Some(body) = def.child_by_field_name("body") {
                for st in named_children(body) {
                    if st.kind() == "expression_statement" {
                        for a in named_children(st).into_iter().filter(|a| a.kind() == "assignment") {
                            let mut ids: Vec<Node<'_>> = a.child_by_field_name("left").into_iter().collect();
                            while let Some(x) = ids.pop() {
                                match x.kind() {
                                    "identifier" => assigns.push(self.t(x).to_owned()),
                                    "pattern_list" | "tuple_pattern" | "list_pattern" => ids.extend(named_children(x).into_iter().rev()),
                                    _ => {}
                                }
                            }
                        }
                        continue;
                    }
                    let f = if st.kind() == "decorated_definition" { st.child_by_field_name("definition") } else { Some(st) };
                    let Some(f) = f.filter(|f| f.kind() == "function_definition") else { continue };
                    let Some(name) = f.child_by_field_name("name") else { continue };
                    let is_async = f.child(0).is_some_and(|c| c.kind() == "async");
                    let params = f.child_by_field_name("parameters").map(|p| self.py_params(p)).unwrap_or_default();
                    let self_stores = match params.first().filter(|p| matches!(p.kind, PyParamKind::Positional | PyParamKind::PositionalOnly)) {
                        Some(first) => self.py_self_stores(f, &first.name),
                        None => Vec::new(),
                    };
                    methods.push(PyMethod { name: self.t(name).to_owned(), is_async, decorators: self.py_decorators(f), params, self_stores });
                }
            }
            classes.push(PyClass { name: s.name.clone(), span, top: s.scope == 0, bases, metaclass, decorators, methods, opaque, subscripted, assigns });
        }
        classes.sort_by_key(|c| c.span);
        self.f.py = Some(PyFacts {
            names,
            all: m.py_all.clone(),
            all_dynamic: m.py_all_dynamic,
            open,
            path_hack: self.text.contains("sys.path") || self.text.contains("addsitedir"),
            free: if m.has_star_import { free.into_iter().collect() } else { Vec::new() },
            classes,
        });
    }

    /// The decorators on `def` (a class or function definition), each as
    /// written without `@` and without a call's arguments.
    fn py_decorators(&self, def: Node<'_>) -> Vec<String> {
        let Some(wrapper) = def.parent().filter(|p| p.kind() == "decorated_definition") else { return Vec::new() };
        named_children(wrapper)
            .into_iter()
            .filter(|d| d.kind() == "decorator")
            .filter_map(|d| d.named_child(0))
            .map(|e| {
                let e = if e.kind() == "call" { e.child_by_field_name("function").unwrap_or(e) } else { e };
                self.t(e).split_whitespace().collect()
            })
            .collect()
    }

    /// The attributes `def` assigns on `selfname` (`self.x = …`, also as
    /// a target of a tuple assignment, a `for` or an augmented
    /// assignment), nested functions, lambdas and classes left out;
    /// sorted, each once (W-205 step 2).
    fn py_self_stores(&self, def: Node<'_>, selfname: &str) -> Vec<String> {
        let mut out = BTreeSet::new();
        let mut stack: Vec<Node<'_>> = def.child_by_field_name("body").into_iter().collect();
        while let Some(x) = stack.pop() {
            for k in named_children(x) {
                if matches!(k.kind(), "function_definition" | "class_definition" | "lambda") {
                    continue;
                }
                stack.push(k);
                let target = match k.kind() {
                    "assignment" | "augmented_assignment" | "for_statement" => k.child_by_field_name("left"),
                    _ => None,
                };
                let mut ts: Vec<Node<'_>> = target.into_iter().collect();
                while let Some(t) = ts.pop() {
                    match t.kind() {
                        "attribute" => {
                            if t.child_by_field_name("object").is_some_and(|o| o.kind() == "identifier" && self.t(o) == selfname)
                                && let Some(a) = t.child_by_field_name("attribute")
                            {
                                out.insert(self.t(a).to_owned());
                            }
                        }
                        "pattern_list" | "tuple_pattern" | "list_pattern" | "list_splat_pattern" => ts.extend(named_children(t)),
                        _ => {}
                    }
                }
            }
        }
        out.into_iter().collect()
    }

    /// A function's parameters, in order, with their kinds (W-205).
    fn py_params(&self, list: Node<'_>) -> Vec<PyParam> {
        let all = named_children(list);
        let slash = all.iter().any(|p| p.kind() == "positional_separator");
        let mut out = Vec::new();
        let mut before_slash = slash;
        let mut keyword_only = false;
        for p in all {
            let (name, kind, default) = match p.kind() {
                "identifier" => (self.t(p).to_owned(), None, false),
                "typed_parameter" => (p.named_child(0).map(|n| self.t(n).to_owned()).unwrap_or_default(), None, false),
                "default_parameter" | "typed_default_parameter" => (p.child_by_field_name("name").map(|n| self.t(n).to_owned()).unwrap_or_default(), None, true),
                "list_splat_pattern" => (p.named_child(0).map(|n| self.t(n).to_owned()).unwrap_or_default(), Some(PyParamKind::VarPositional), false),
                "dictionary_splat_pattern" => (p.named_child(0).map(|n| self.t(n).to_owned()).unwrap_or_default(), Some(PyParamKind::VarKeyword), false),
                "keyword_separator" => ("*".to_owned(), Some(PyParamKind::Marker), false),
                "positional_separator" => ("/".to_owned(), Some(PyParamKind::Marker), false),
                _ => continue,
            };
            // `*args: int` is a typed_parameter around a list_splat_pattern.
            let kind = kind.or_else(|| match p.named_child(0).map(|c| c.kind()) {
                Some("list_splat_pattern") if p.kind() == "typed_parameter" => Some(PyParamKind::VarPositional),
                Some("dictionary_splat_pattern") if p.kind() == "typed_parameter" => Some(PyParamKind::VarKeyword),
                _ => None,
            });
            let name = if matches!(kind, Some(PyParamKind::Marker)) { name } else { name.trim_start_matches('*').to_owned() };
            let kind = match kind {
                Some(PyParamKind::Marker) if name == "/" => {
                    before_slash = false;
                    PyParamKind::Marker
                }
                Some(PyParamKind::Marker) | Some(PyParamKind::VarPositional) => {
                    keyword_only = true;
                    kind.expect("matched")
                }
                Some(k) => k,
                None if before_slash => PyParamKind::PositionalOnly,
                None if keyword_only => PyParamKind::KeywordOnly,
                None => PyParamKind::Positional,
            };
            out.push(PyParam { name, kind, default });
        }
        out
    }

    /// `declare module "./x" { interface I { … } }` merges into `./x`'s
    /// `I`: a use of it, as a type-only named import.
    fn augmentations(&mut self) {
        for top in named_children(self.root) {
            let decl = if top.kind() == "export_statement" { top.child_by_field_name("declaration") } else { Some(top) };
            let Some(module) = decl.filter(|d| d.kind() == "ambient_declaration").and_then(|d| d.named_child(0)).filter(|m| m.kind() == "module") else {
                continue;
            };
            let Some(source) = module.child_by_field_name("name").and_then(|n| self.string_literal(n)) else { continue };
            let Some(body) = module.child_by_field_name("body") else { continue };
            for stmt in named_children(body) {
                let d = if stmt.kind() == "export_statement" { stmt.child_by_field_name("declaration") } else { Some(stmt) };
                let Some(d) = d.filter(|d| matches!(d.kind(), "interface_declaration" | "class_declaration" | "enum_declaration" | "module" | "internal_module")) else {
                    continue;
                };
                let Some(name) = d.child_by_field_name("name") else { continue };
                let span = (name.start_byte(), name.end_byte());
                self.f.imports.push(ImportFact {
                    source: source.clone(),
                    kind: ImportKind::Named(self.t(name).to_owned()),
                    local: None,
                    span,
                    uses: vec![span],
                    members: Some(Vec::new()),
                    type_only: true,
                    guarded: false,
                    type_checking: false,
                    stmt: span,
                });
            }
        }
    }

    /// The member names read off a binding; `None` if it escapes.
    fn members(&self, uses: &[Span], expected: &[String]) -> Option<Vec<Member>> {
        let mut out = Vec::new();
        for &(s, e) in uses {
            let node = self.root.descendant_for_byte_range(s, e)?;
            if expected.is_empty() && !self.python {
                match self.computed_member(node) {
                    Computed::No => {}
                    Computed::Named(name, span) => {
                        out.push(Member { name, span });
                        continue;
                    }
                    Computed::Names(names) => {
                        out.extend(names.into_iter().map(|(name, span)| Member { name, span }));
                        continue;
                    }
                    Computed::Escapes => return None,
                }
            }
            let mut chain: Vec<(String, Span)> = Vec::new();
            let mut cur = node;
            while let Some(p) = cur.parent() {
                let (obj, prop) = match p.kind() {
                    "member_expression" => ("object", "property"),
                    "attribute" => ("object", "attribute"),
                    "nested_type_identifier" => ("module", "name"),
                    "jsx_member_expression" => ("object", "property"),
                    "nested_identifier" => ("object", "property"),
                    _ => break,
                };
                let is_object = p.child_by_field_name(obj).is_some_and(|o| o.id() == cur.id())
                    || (p.kind() == "nested_type_identifier" && p.named_child(0).is_some_and(|o| o.id() == cur.id()));
                if !is_object {
                    break;
                }
                let Some(pn) = p.child_by_field_name(prop).or_else(|| p.named_child(p.named_child_count().saturating_sub(1) as u32)) else {
                    break;
                };
                chain.push((self.t(pn).to_owned(), (pn.start_byte(), pn.end_byte())));
                cur = p;
                if chain.len() > expected.len() {
                    break;
                }
            }
            let prefix_ok = chain.iter().zip(expected).all(|(c, x)| &c.0 == x);
            if !prefix_ok {
                // `a.other` through `import a.b`: another module's member.
                continue;
            }
            match chain.get(expected.len()) {
                Some((name, span)) => out.push(Member { name: name.clone(), span: *span }),
                None => return None,
            }
        }
        out.sort_by_key(|a| a.span);
        Some(out)
    }

    /// `styles["a"]`, `styles[x]` and `const { a, b } = styles`: reads of a
    /// binding that `.name` access does not cover (JS and TS only).
    fn computed_member(&self, node: Node<'_>) -> Computed {
        let Some(p) = node.parent() else { return Computed::No };
        match p.kind() {
            "subscript_expression" if p.child_by_field_name("object").is_some_and(|o| o.id() == node.id()) => {
                let Some(index) = p.child_by_field_name("index") else { return Computed::Escapes };
                match self.string_literal(index) {
                    Some(name) => Computed::Named(name, (index.start_byte(), index.end_byte())),
                    None => Computed::Escapes,
                }
            }
            "variable_declarator" if p.child_by_field_name("value").is_some_and(|v| v.id() == node.id()) => {
                let Some(pattern) = p.child_by_field_name("name").filter(|n| n.kind() == "object_pattern") else { return Computed::No };
                let mut names = Vec::new();
                for c in named_children(pattern) {
                    match c.kind() {
                        "shorthand_property_identifier_pattern" => names.push((self.t(c).to_owned(), (c.start_byte(), c.end_byte()))),
                        "pair_pattern" => {
                            let Some(key) = c.child_by_field_name("key") else { return Computed::Escapes };
                            let name = match key.kind() {
                                "property_identifier" => self.t(key).to_owned(),
                                _ => match self.string_literal(key) {
                                    Some(n) => n,
                                    None => return Computed::Escapes,
                                },
                            };
                            names.push((name, (key.start_byte(), key.end_byte())));
                        }
                        "object_assignment_pattern" => {
                            let Some(left) = c.child_by_field_name("left") else { return Computed::Escapes };
                            names.push((self.t(left).to_owned(), (left.start_byte(), left.end_byte())));
                        }
                        // `...rest` takes every other name: the binding escapes.
                        _ => return Computed::Escapes,
                    }
                }
                Computed::Names(names)
            }
            _ => Computed::No,
        }
    }

    fn string_literal(&self, n: Node<'_>) -> Option<String> {
        match n.kind() {
            "string" => {
                if named_children(n).iter().any(|c| c.kind() == "interpolation") {
                    return None;
                }
                Some(unquote(self.t(n)))
            }
            _ => None,
        }
    }

    /// A template's static prefix, if any part is dynamic.
    fn template_prefix(&self, n: Node<'_>) -> Option<String> {
        let parts = named_children(n);
        let dynamic = parts.iter().any(|c| matches!(c.kind(), "template_substitution" | "interpolation"));
        if !dynamic {
            return None;
        }
        let mut prefix = String::new();
        for c in parts {
            match c.kind() {
                "string_fragment" | "string_content" => prefix.push_str(self.t(c)),
                "string_start" => {}
                _ => break,
            }
        }
        Some(prefix)
    }

    fn walk(&mut self, root: Node<'a>) {
        let mut stack = vec![root];
        while let Some(n) = stack.pop() {
            match n.kind() {
                "call_expression" | "call" => self.call(n),
                "import_statement" | "export_statement" if !self.python => self.statement_source(n),
                "string_fragment" | "string_content" => {
                    let t = self.t(n);
                    push_tokens(self.f, t);
                    // The fragment right before `${…}` is a class-name prefix.
                    if let Some(next) = n.next_sibling()
                        && matches!(next.kind(), "template_substitution" | "interpolation")
                        && !t.ends_with(char::is_whitespace)
                        && let Some(last) = t.split_whitespace().last()
                    {
                        self.f.class_prefixes.push(last.to_owned());
                    }
                }
                _ => {}
            }
            let mut c = n.walk();
            let kids: Vec<Node<'a>> = n.children(&mut c).collect();
            stack.extend(kids.into_iter().rev());
        }
    }

    /// The `from "x"` of an import or export statement, and the
    /// `require("x")` of `import x = require("x")`.
    fn statement_source(&mut self, n: Node<'_>) {
        let form = if n.kind() == "import_statement" { SpecForm::Import } else { SpecForm::Export };
        let type_only = children(n).iter().any(|c| c.kind() == "type");
        let mut sources: Vec<Node<'_>> = n.child_by_field_name("source").into_iter().collect();
        for c in named_children(n).into_iter().filter(|c| c.kind() == "import_require_clause") {
            sources.extend(c.child_by_field_name("source"));
        }
        for s in sources {
            if let Some(spec) = self.string_literal(s) {
                self.f.specifiers.push(Specifier { spec, span: (s.start_byte(), s.end_byte()), form, type_only });
            }
        }
    }

    fn call(&mut self, n: Node<'_>) {
        let Some(func) = n.child_by_field_name("function") else { return };
        let fname = self.t(func);
        let is_js_import = func.kind() == "import";
        let is_require = !self.python && fname == "require";
        let is_py_import = self.python && matches!(fname, "importlib.import_module" | "import_module" | "__import__");
        if !(is_js_import || is_require || is_py_import) {
            return;
        }
        let Some(arg) = n.child_by_field_name("arguments").and_then(|a| a.named_child(0)) else { return };
        let span = (n.start_byte(), n.end_byte());
        if let Some(lit) = self.string_literal(arg) {
            if !self.python {
                let form = if is_require { SpecForm::Require } else { SpecForm::Dynamic };
                self.f.specifiers.push(Specifier { spec: lit.clone(), span: (arg.start_byte(), arg.end_byte()), form, type_only: false });
            }
            self.f.dynamic_imports.push(DynamicImport { spec: lit, prefix: false, span });
            return;
        }
        let prefix = match arg.kind() {
            "template_string" | "string" => self.template_prefix(arg),
            "binary_expression" => arg.child_by_field_name("left").and_then(|l| self.string_literal(l)),
            _ => None,
        };
        match prefix {
            Some(p) if !p.is_empty() => self.f.dynamic_imports.push(DynamicImport { spec: p, prefix: true, span }),
            _ => {
                if self.f.dynamic.is_none() {
                    self.f.dynamic = Some(format!("`{}` with a computed name", fname.split_whitespace().collect::<String>()));
                }
            }
        }
    }
}

fn unquote(s: &str) -> String {
    let s = s.trim();
    let s = s.trim_start_matches(|c: char| c.is_ascii_alphabetic() && c != '"' && c != '\'');
    let s = s.trim_start_matches("\"\"\"").trim_end_matches("\"\"\"").trim_start_matches("'''").trim_end_matches("'''");
    s.trim_matches(|c| c == '"' || c == '\'' || c == '`').to_owned()
}

/// Whether a comment carries a JSDoc tag as a whole word (`@package` is
/// not `@packageDocumentation`).
fn jsdoc_tag(comment: &str, tag: &str) -> bool {
    comment.match_indices(tag).any(|(i, _)| {
        let after = comment[i + tag.len()..].chars().next();
        !after.is_some_and(|c| c.is_ascii_alphanumeric() || c == '_')
    })
}

/// Every `--name` of a script or a page (not `a--b`): it may set that
/// custom property at run time.
fn custom_names(text: &str) -> Vec<String> {
    let b = text.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while let Some(at) = text[i..].find("--") {
        let s = i + at;
        i = s + 2;
        let ident = |c: u8| c.is_ascii_alphanumeric() || c == b'-' || c == b'_';
        if s > 0 && ident(b[s - 1]) {
            continue;
        }
        let mut e = i;
        while e < b.len() && ident(b[e]) {
            e += 1;
        }
        if e > i && (b[i].is_ascii_alphabetic() || b[i] == b'_') {
            out.push(text[s..e].to_owned());
        }
        i = e.max(i);
    }
    out.sort();
    out.dedup();
    out
}

/// A name that can be a class: no colon, slash or bracket, so a utility
/// framework's `md:w-1/2` is not one.
fn class_like(w: &str) -> bool {
    let w = w.strip_prefix('-').unwrap_or(w);
    w.chars().next().is_some_and(|c| c.is_ascii_alphabetic() || c == '_') && w.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

/// The text of a string literal, or of a template with nothing
/// interpolated, and where it starts.
fn static_text<'t>(n: Node<'t>, text: &'t str) -> Option<(usize, &'t str)> {
    match n.kind() {
        "string" => {
            let (a, b) = (n.start_byte() + 1, n.end_byte().checked_sub(1)?);
            (a <= b).then(|| (a, &text[a..b]))
        }
        "template_string" if !children(n).iter().any(|c| c.kind() == "template_substitution") => {
            let (a, b) = (n.start_byte() + 1, n.end_byte().checked_sub(1)?);
            (a <= b).then(|| (a, &text[a..b]))
        }
        "jsx_expression" => static_text(named_children(n).into_iter().next()?, text),
        _ => None,
    }
}

/// `className="a b"`, `className={"a b"}`, `className={`a b`}` (and
/// `class=`): the words, each at its place (W-199).
fn jsx_classes(root: Node<'_>, text: &str, f: &mut FileFacts) {
    let mut stack = vec![root];
    while let Some(n) = stack.pop() {
        if n.kind() == "jsx_attribute" {
            let kids = named_children(n);
            if let (Some(name), Some(value)) = (kids.first(), kids.get(1))
                && name.kind() == "property_identifier"
                && matches!(&text[name.byte_range()], "className" | "class")
                && let Some((base, raw)) = static_text(*value, text)
            {
                let mut at = 0;
                for w in raw.split_whitespace() {
                    let start = raw[at..].find(w).map_or(at, |o| at + o);
                    at = start + w.len();
                    if class_like(w) {
                        f.class_uses.push(ClassUse { name: w.to_owned(), span: (base + start, base + at) });
                    }
                }
            }
            continue;
        }
        stack.extend(children(n));
    }
    f.class_uses.sort_by_key(|c| c.span);
}

fn css(root: Node<'_>, text: &str, f: &mut FileFacts) {
    let mut stack = vec![root];
    while let Some(n) = stack.pop() {
        if n.kind() == "class_selector"
            && let Some(cn) = named_children(n).into_iter().rev().find(|c| c.kind() == "class_name")
        {
            let name: String = text[cn.byte_range()].chars().filter(|c| *c != '\\').collect();
            let mut rule = None;
            if let Some(sel) = n.parent()
                && sel.kind() == "selectors"
                && sel.named_child_count() == 1
                && let Some(rs) = sel.parent()
                && rs.kind() == "rule_set"
            {
                rule = Some(full_lines(text, rs.start_byte(), rs.end_byte()));
            }
            f.css_classes.push(CssClass { name, span: (cn.start_byte(), cn.end_byte()), rule });
        }
        if n.kind() == "at_rule" || n.kind() == "declaration" {
            // `@apply a b`, `composes: a b` name classes too.
            let t = &text[n.byte_range()];
            if t.starts_with("@apply") || t.starts_with("composes") {
                push_tokens(f, t.trim_start_matches("@apply").trim_start_matches("composes:"));
            }
        }
        let mut c = n.walk();
        let kids: Vec<Node<'_>> = n.children(&mut c).collect();
        stack.extend(kids.into_iter().rev());
    }
    f.css_classes.sort_by_key(|c| c.span);
}

/// HTML: every word may be a class (PurgeCSS's default extractor), and
/// `<script src>` / `<link href>` name files.
fn html(text: &str, f: &mut FileFacts) {
    // A style the graph cannot read: an inline `<style>`, a stylesheet of another host (W-199).
    f.markup_opaque = text.contains("<style");
    for t in text.split(|c: char| c.is_whitespace() || matches!(c, '"' | '\'' | '<' | '>' | '=' | '{' | '}' | '(' | ')' | ',' | ';' | '`')) {
        if !t.is_empty() && t.len() <= 100 {
            f.class_tokens.push(t.to_owned());
        }
    }
    for tag in ["<script", "<link"] {
        let mut rest = text;
        while let Some(i) = rest.find(tag) {
            rest = &rest[i + tag.len()..];
            let end = rest.find('>').unwrap_or(rest.len());
            let attrs = &rest[..end];
            for key in ["src=", "href="] {
                if let Some(k) = attrs.find(key) {
                    let v = attrs[k + key.len()..].trim_start();
                    let q = v.chars().next().unwrap_or(' ');
                    let v = if q == '"' || q == '\'' { v[1..].split(q).next().unwrap_or_default() } else { v.split_whitespace().next().unwrap_or_default() };
                    if !v.is_empty() && !v.contains("://") && !v.starts_with("//") {
                        f.links.push(v.to_owned());
                    } else if tag == "<link" && key == "href=" && (attrs.contains("stylesheet") || v.split(['?', '#']).next().is_some_and(|x| x.ends_with(".css"))) {
                        f.markup_opaque = true;
                    }
                }
            }
        }
    }
}
