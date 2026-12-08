//! Rule packs: layout, manifest and presets (SR-RULE-PACKS decisions 3–5
//! and 11). Where they are found is `search.rs` (SR-PACK-LOOKUP).

use crate::LoadError;
use crate::rule::{OnDemand, RESERVED_NAMESPACES, RuleFile, cases_of, examples_of, parse_cases, parse_rule};
use snipe_cache::{Key, KeyBuilder};
use snipe_config::{RawScope, RuleSetting, ScopeMap};
use snipe_core::Language;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// One first-party pack and where it is published (L6 decision 11,
/// SR-RULE-PACKS decision 2). A pack is published on a registry only when
/// that registry's name is `Some`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FirstPartyPack {
    /// The folder under `packs/` and the name `extends` resolves to.
    pub short: &'static str,
    /// `name` in its `snipe-pack.toml`: the npm name when it is on npm,
    /// else the PyPI name.
    pub manifest: &'static str,
    pub npm: Option<&'static str>,
    pub pypi: Option<&'static str>,
}

impl FirstPartyPack {
    /// The Python module a PyPI copy installs as.
    pub fn module(&self) -> Option<String> {
        self.pypi.map(|d| d.replace('-', "_"))
    }

    /// The name on one registry: `npm` or `pypi`.
    pub fn on(&self, registry: &str) -> Option<&'static str> {
        match registry {
            "npm" => self.npm,
            "pypi" => self.pypi,
            _ => None,
        }
    }
}

const fn both(short: &'static str, npm: &'static str, pypi: &'static str) -> FirstPartyPack {
    FirstPartyPack { short, manifest: npm, npm: Some(npm), pypi: Some(pypi) }
}

const fn npm_only(short: &'static str, npm: &'static str) -> FirstPartyPack {
    FirstPartyPack { short, manifest: npm, npm: Some(npm), pypi: None }
}

const fn pypi_only(short: &'static str, pypi: &'static str) -> FirstPartyPack {
    FirstPartyPack { short, manifest: pypi, npm: None, pypi: Some(pypi) }
}

/// The twenty-seven first-party packs: twenty on npm, eighteen on PyPI (the
/// decider's rulings of 2026-10-24: W-31's split, and W-32's two npm-only
/// library packs; of 2026-10-25, W-53's four security packs; of
/// 2026-10-26, W-62's `scss` pack on both registries and W-63's npm-only
/// `css-modules` pack; of 2026-10-27, W-103's `spell` pack on both; and of
/// 2026-10-29, W-128's `deps` pack on both; and of 2026-10-30, W-139's
/// npm-only `nextjs` pack, ruled on W-144, and the five PyPI-only framework
/// packs, ruled on W-138: `django`, `fastapi`, `airflow`, `numpy`, `pandas`;
/// and the npm-only `testing` pack, ruled on W-144; and W-145's `tailwind`
/// pack on both, ruled 2026-10-30).
/// `scripts/package.py` reads this table, so it is the one list of what is
/// published where.
pub const FIRST_PARTY_PACKS: &[FirstPartyPack] = &[
    both("js", "@snipelint/rules-js", "snipelint-rules-js"),
    npm_only("ts", "@snipelint/rules-ts"),
    both("react", "@snipelint/rules-react", "snipelint-rules-react"),
    npm_only("node", "@snipelint/rules-node"),
    npm_only("stencil", "@snipelint/rules-stencil"),
    both("html", "@snipelint/rules-html", "snipelint-rules-html"),
    both("css", "@snipelint/rules-css", "snipelint-rules-css"),
    both("scss", "@snipelint/rules-scss", "snipelint-rules-scss"),
    npm_only("css-modules", "@snipelint/rules-css-modules"),
    pypi_only("python", "snipelint-rules-python"),
    both("data", "@snipelint/rules-data", "snipelint-rules-data"),
    npm_only("tanstack-query", "@snipelint/rules-tanstack-query"),
    npm_only("redux-toolkit", "@snipelint/rules-redux-toolkit"),
    both("security-js", "@snipelint/rules-security-js", "snipelint-rules-security-js"),
    npm_only("security-ts", "@snipelint/rules-security-ts"),
    both("security-html", "@snipelint/rules-security-html", "snipelint-rules-security-html"),
    pypi_only("security-python", "snipelint-rules-security-python"),
    both("spell", "@snipelint/rules-spell", "snipelint-rules-spell"),
    both("deps", "@snipelint/rules-deps", "snipelint-rules-deps"),
    npm_only("nextjs", "@snipelint/rules-nextjs"),
    pypi_only("django", "snipelint-rules-django"),
    pypi_only("fastapi", "snipelint-rules-fastapi"),
    pypi_only("airflow", "snipelint-rules-airflow"),
    pypi_only("numpy", "snipelint-rules-numpy"),
    pypi_only("pandas", "snipelint-rules-pandas"),
    npm_only("testing", "@snipelint/rules-testing"),
    both("tailwind", "@snipelint/rules-tailwind", "snipelint-rules-tailwind"),
];

/// The first-party providers (SR-RULE-PACKS decision 19): npm only, each
/// the provider of one pack, whose manifest names it in `providers`.
/// `scripts/package.py` reads this table.
pub const FIRST_PARTY_PROVIDERS: &[(&str, &str)] = &[("@snipelint/provider-tailwind", "tailwind")];

/// A pack's manifest, read from its folder.
pub fn read_manifest(dir: &Path) -> Option<PackManifest> {
    toml::from_str(&fs::read_to_string(dir.join("snipe-pack.toml")).ok()?).ok()
}

/// Every namespace a first-party pack owns, in [`namespace_pack`]'s order.
pub const FIRST_PARTY_NAMESPACES: &[&str] = &[
    "js", "ts", "react", "node", "stencil", "html", "css", "scss", "css-modules", "py", "data", "md", "json", "yaml", "toml", "tanstack-query", "redux-toolkit",
    "sec-js", "sec-ts", "sec-html", "sec-py", "spell", "deps", "next", "django",
    "fastapi", "airflow", "numpy", "pandas", "testing", "tailwind",
];

/// The fixed namespace-to-pack map (decision 4).
pub fn namespace_pack(namespace: &str) -> Option<&'static str> {
    Some(match namespace {
        "js" => "js",
        "ts" => "ts",
        "react" => "react",
        "node" => "node",
        "stencil" => "stencil",
        "html" => "html",
        "css" => "css",
        "scss" => "scss",
        "css-modules" => "css-modules",
        "py" => "python",
        "data" | "md" | "json" | "yaml" | "toml" => "data",
        "tanstack-query" => "tanstack-query",
        "redux-toolkit" => "redux-toolkit",
        "sec-js" => "security-js",
        "sec-ts" => "security-ts",
        "sec-html" => "security-html",
        "sec-py" => "security-python",
        "spell" => "spell",
        "deps" => "deps",
        "next" => "nextjs",
        "django" => "django",
        "fastapi" => "fastapi",
        "airflow" => "airflow",
        "numpy" => "numpy",
        "pandas" => "pandas",
        "testing" => "testing",
        "tailwind" => "tailwind",
        _ => return None,
    })
}

/// The first-party pack with this short name.
pub fn first_party(short: &str) -> &'static FirstPartyPack {
    FIRST_PARTY_PACKS.iter().find(|p| p.short == short).expect("a first-party pack")
}

/// The first-party pack published under this npm name.
pub fn first_party_npm(name: &str) -> Option<&'static FirstPartyPack> {
    FIRST_PARTY_PACKS.iter().find(|p| p.npm == Some(name))
}

/// The first-party pack published under this PyPI name, in any spelling
/// PEP 503 treats as the same.
pub fn first_party_pypi(name: &str) -> Option<&'static FirstPartyPack> {
    let norm = name.to_ascii_lowercase().replace(['_', '.'], "-");
    FIRST_PARTY_PACKS.iter().find(|p| p.pypi == Some(norm.as_str()))
}

/// One `extends` entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExtendsSpec {
    /// `snipe:<namespace>/<preset>`.
    FirstParty { pack: &'static str, preset: String },
    /// `npm:<package>`: every rule of the pack at its own severity.
    Npm(String),
    /// `pypi:<distribution>`.
    Pypi(String),
    /// `path:<folder>`, relative to the config file.
    Path(String),
}

impl ExtendsSpec {
    pub fn parse(spec: &str) -> Result<ExtendsSpec, String> {
        if let Some(rest) = spec.strip_prefix("snipe:") {
            let Some((ns, name)) = rest.split_once('/').filter(|(a, b)| !a.is_empty() && !b.is_empty()) else {
                return Err(format!("`{spec}`: a first-party preset is `snipe:<namespace>/<preset>`, e.g. `snipe:js/recommended`"));
            };
            let Some(pack) = namespace_pack(ns) else {
                let near = snipe_config::did_you_mean(ns, FIRST_PARTY_NAMESPACES.iter().copied()).map(|n| format!("; did you mean `{n}`?")).unwrap_or_default();
                return Err(format!("`{spec}`: no first-party pack has the namespace `{ns}`{near}"));
            };
            let _ = name;
            return Ok(ExtendsSpec::FirstParty { pack, preset: rest.to_owned() });
        }
        if let Some(rest) = spec.strip_prefix("npm:").filter(|r| !r.is_empty()) {
            return Ok(ExtendsSpec::Npm(rest.to_owned()));
        }
        if let Some(rest) = spec.strip_prefix("pypi:").filter(|r| !r.is_empty()) {
            return Ok(ExtendsSpec::Pypi(rest.to_owned()));
        }
        if let Some(rest) = spec.strip_prefix("path:").filter(|r| !r.is_empty()) {
            return Ok(ExtendsSpec::Path(rest.to_owned()));
        }
        Err(format!("`{spec}`: an `extends` entry starts with `snipe:`, `npm:`, `pypi:` or `path:`"))
    }
}

/// `snipe-pack.toml`.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PackManifest {
    pub name: String,
    pub version: String,
    pub min_snipe: String,
    pub languages: Vec<String>,
    #[serde(default)]
    pub presets: Vec<String>,
    pub description: Option<String>,
    /// The providers whose tables its rules read: npm package names
    /// (SR-RULE-PACKS decision 19). Each is also an npm dependency of the
    /// pack, pinned to the release's version.
    #[serde(default)]
    pub providers: Vec<String>,
}

/// `presets/<namespace>/<name>.toml`.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct PresetFile {
    description: Option<String>,
    /// First-party presets this one switches on first, as `snipe:` specs
    /// (SR-RULE-PACKS decision 3).
    #[serde(default)]
    extends: Vec<String>,
    #[serde(default)]
    rules: BTreeMap<String, RuleSetting>,
    /// `[scope.<name>]`: groups of files the preset gives their own
    /// settings (SR-CONFIG decision 3).
    #[serde(default)]
    scope: ScopeMap,
}

#[derive(Clone, Debug)]
pub struct Preset {
    pub name: String,
    pub description: Option<String>,
    /// `snipe:<namespace>/<preset>` entries, resolved as `extends`
    /// entries before this preset's own `[rules]`.
    pub extends: Vec<String>,
    pub rules: BTreeMap<String, RuleSetting>,
    /// The scopes it ships, in order; each has `files`.
    pub scope: Vec<(String, RawScope)>,
}

/// A loaded pack.
#[derive(Debug)]
pub struct RulePack {
    pub manifest: PackManifest,
    pub dir: PathBuf,
    pub first_party: bool,
    /// Shared with every rule set that loads the pack (W-172).
    pub rules: Vec<Arc<RuleFile>>,
    pub presets: BTreeMap<String, Preset>,
    /// `data/` tables, parsed once and shared read-only
    /// (SR-ARCHITECTURE decision 15c), keyed by their path under `data/`
    /// without the extension.
    pub data: Arc<BTreeMap<String, Arc<serde_json::Value>>>,
    pub data_hash: Key,
}

impl RulePack {
    pub fn label(&self) -> String {
        format!("{}@{}", self.manifest.name, self.manifest.version)
    }
}

fn read_rules(dir: &Path, errors: &mut Vec<LoadError>) -> Vec<RuleFile> {
    let mut rules = Vec::new();
    let Ok(namespaces) = fs::read_dir(dir) else { return rules };
    let mut namespaces: Vec<_> = namespaces.flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect();
    namespaces.sort();
    for ns_dir in namespaces {
        let ns = ns_dir.file_name().unwrap_or_default().to_string_lossy().into_owned();
        let Ok(files) = fs::read_dir(&ns_dir) else { continue };
        let mut files: Vec<_> = files.flatten().map(|e| e.path()).collect();
        files.sort();
        for file in files {
            if file.is_dir() {
                errors.push(LoadError::new(
                    Some(file.clone()),
                    "rule files live at `<namespace>/<name>.md`, one folder deep (SR-RULE-FORMAT decision 1)",
                ));
                continue;
            }
            let name = file.file_name().unwrap_or_default().to_string_lossy().into_owned();
            if !name.ends_with(".md") || name.ends_with(".cases.md") || name.eq_ignore_ascii_case("README.md") {
                continue;
            }
            let expected = format!("{ns}/{}", name.trim_end_matches(".md"));
            let text = match fs::read_to_string(&file) {
                Ok(t) => t,
                Err(e) => {
                    errors.push(LoadError::new(Some(file.clone()), format!("cannot read: {e}")));
                    continue;
                }
            };
            match parse_rule(&file, &text, Some(&expected)) {
                Ok(mut rule) => {
                    let cases_path = file.with_file_name(format!("{}.cases.md", name.trim_end_matches(".md")));
                    if let Ok(cases_text) = fs::read_to_string(&cases_path) {
                        match parse_cases(&cases_path, &cases_text) {
                            Ok(_) => {
                                // Checked now, read again when asked for (W-172).
                                rule.cases = OnDemand::later(cases_path.clone(), cases_of);
                                rule.hash = KeyBuilder::new("rule").part(rule.hash.0).part(&cases_text).key();
                            }
                            Err(e) => errors.extend(e),
                        }
                    }
                    rule.examples = OnDemand::later(file.clone(), examples_of);
                    rules.push(rule);
                }
                Err(e) => errors.extend(e),
            }
        }
    }
    rules
}

/// Load the rule files of a folder: local rules or a pack's `rules/`.
pub fn load_rules_dir(dir: &Path) -> Result<Vec<RuleFile>, Vec<LoadError>> {
    let mut errors = Vec::new();
    let rules = read_rules(dir, &mut errors);
    if errors.is_empty() { Ok(rules) } else { Err(errors) }
}

fn read_data(dir: &Path, errors: &mut Vec<LoadError>) -> (BTreeMap<String, Arc<serde_json::Value>>, Key) {
    let mut out = BTreeMap::new();
    let mut key = KeyBuilder::new("data");
    let mut stack = vec![dir.to_path_buf()];
    let mut files = Vec::new();
    // A folder is entered once, by its real path, so a symlink cycle in
    // `data/` ends instead of looping forever.
    let mut entered = std::collections::BTreeSet::new();
    while let Some(d) = stack.pop() {
        if !entered.insert(fs::canonicalize(&d).unwrap_or_else(|_| d.clone())) {
            continue;
        }
        let Ok(entries) = fs::read_dir(&d) else { continue };
        for e in entries.flatten() {
            let p = e.path();
            if p.is_dir() {
                stack.push(p);
            } else if p.extension().is_some_and(|x| x == "json") {
                files.push(p);
            }
        }
    }
    files.sort();
    for f in files {
        let rel = snipe_core::normalize_path(f.strip_prefix(dir).unwrap_or(&f));
        let name = rel.trim_end_matches(".json").to_owned();
        match fs::read_to_string(&f) {
            Ok(text) => match serde_json::from_str(&text) {
                Ok(v) => {
                    key.push(&rel);
                    key.push(&text);
                    out.insert(name, Arc::new(v));
                }
                Err(e) => errors.push(LoadError::new(Some(f.clone()), format!("invalid JSON data table: {e}"))),
            },
            Err(e) => errors.push(LoadError::new(Some(f.clone()), format!("cannot read: {e}"))),
        }
    }
    (out, key.key())
}

/// Load a pack from its folder. A pack with any failing rule is refused
/// as a whole (decision 13). It is first-party if its manifest names a
/// first-party pack; [`load_pack_from`] also asks where it was found.
pub fn load_pack(dir: &Path) -> Result<RulePack, Vec<LoadError>> {
    load_pack_from(dir, true)
}

/// What a pack's load reads, as each file's and folder's path, size and
/// modification time: the manifest, `rules/`, `presets/` and `data/`. Two
/// equal stamps mean the same pack, without reading a file. Kept as a
/// hash: the list itself is ~2,000 paths a pack (W-172).
type Stamp = u64;

fn stamp(dir: &Path) -> Stamp {
    let mut out = Vec::new();
    let mut note = |p: &Path, m: &fs::Metadata| out.push((p.to_path_buf(), m.len(), m.modified().ok()));
    let manifest = dir.join("snipe-pack.toml");
    if let Ok(m) = fs::metadata(&manifest) {
        note(&manifest, &m);
    }
    // Depth-first, at most eight folders deep, so a symlink cycle ends.
    let mut stack: Vec<(PathBuf, usize)> = ["rules", "presets", "data"].iter().map(|s| (dir.join(s), 0)).collect();
    while let Some((d, depth)) = stack.pop() {
        let Ok(m) = fs::metadata(&d) else { continue };
        note(&d, &m);
        let Ok(entries) = fs::read_dir(&d) else { continue };
        for e in entries.flatten() {
            let p = e.path();
            match fs::metadata(&p) {
                Ok(m) if m.is_dir() => {
                    if depth < 8 {
                        stack.push((p, depth + 1));
                    }
                }
                Ok(m) => note(&p, &m),
                Err(_) => {}
            }
        }
    }
    out.sort();
    let mut h = std::collections::hash_map::DefaultHasher::new();
    std::hash::Hash::hash(&out, &mut h);
    std::hash::Hasher::finish(&h)
}

/// The packs this process has loaded, most recently used first: a warm
/// process (`mcp`, `lsp`, `daemon`) loads a project per request, and a pack
/// whose files are unchanged is not read and parsed again (W-172; SR-CACHE
/// decision 8's in-memory tier).
#[allow(clippy::type_complexity)]
static PACKS: std::sync::Mutex<Vec<((PathBuf, bool), Stamp, Arc<RulePack>)>> = std::sync::Mutex::new(Vec::new());

/// How many loaded packs a process keeps.
const PACKS_KEPT: usize = 64;

/// The packs this process has loaded once. A pack is kept from its second
/// load on: a one-shot run loads each pack once and keeps none, so it holds
/// no copy of a rule its rule set has dropped (W-172).
static SEEN: std::sync::Mutex<Vec<(PathBuf, bool)>> = std::sync::Mutex::new(Vec::new());

/// Set by a process that loads a project per request (`mcp`, `lsp`, the
/// daemon): it will load every pack again, so each is kept from its first
/// load. Left to the second load, the second request pays the whole parse of
/// every pack, a tail the first (and every later) request does not (CI-mcp-p95).
static KEEP_FIRST: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Keep every pack this process loads from its first load, not its second:
/// for a long-lived process that serves many requests, the one-shot rule
/// (nothing kept until a pack is loaded twice) is the wrong way round.
pub fn keep_packs_from_first_load() {
    KEEP_FIRST.store(true, std::sync::atomic::Ordering::Relaxed);
}

/// [`load_pack_from`], from this process's memory when the pack's files
/// have not changed since it was last loaded. A refused pack is never kept.
pub fn load_pack_cached(dir: &Path, first_party_origin: bool) -> Result<Arc<RulePack>, Vec<LoadError>> {
    let key = (dir.to_path_buf(), first_party_origin);
    if !KEEP_FIRST.load(std::sync::atomic::Ordering::Relaxed) {
        let mut seen = SEEN.lock().unwrap_or_else(|e| e.into_inner());
        if !seen.contains(&key) {
            seen.push(key);
            return Ok(Arc::new(load_pack_from(dir, first_party_origin)?));
        }
    }
    let now = stamp(dir);
    {
        let mut kept = PACKS.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(i) = kept.iter().position(|(k, s, _)| *k == key && *s == now) {
            let hit = kept.remove(i);
            let pack = hit.2.clone();
            kept.insert(0, hit);
            return Ok(pack);
        }
    }
    let pack = Arc::new(load_pack_from(dir, first_party_origin)?);
    let mut kept = PACKS.lock().unwrap_or_else(|e| e.into_inner());
    kept.retain(|(k, _, _)| *k != key);
    kept.insert(0, (key, now, pack.clone()));
    kept.truncate(PACKS_KEPT);
    Ok(pack)
}

/// Load a pack found through `extends`. `first_party_origin` says whether
/// the spec could only resolve to a first-party install (`snipe:`, or
/// `npm:`/`pypi:` naming a first-party package): a pack reached any other
/// way is third-party even if its manifest copies a first-party name, so it
/// cannot use `native:` or the reserved namespaces (decision 10).
pub fn load_pack_from(dir: &Path, first_party_origin: bool) -> Result<RulePack, Vec<LoadError>> {
    let manifest_path = dir.join("snipe-pack.toml");
    let text = fs::read_to_string(&manifest_path)
        .map_err(|e| vec![LoadError::new(Some(manifest_path.clone()), format!("cannot read the pack manifest: {e}"))])?;
    let manifest: PackManifest = toml::from_str(&text)
        .map_err(|e| vec![LoadError::new(Some(manifest_path.clone()), format!("invalid pack manifest: {}", e.message()))])?;

    let mut errors = Vec::new();
    let ours = semver::Version::parse(snipe_core::VERSION).expect("engine version is semver");
    match semver::Version::parse(&manifest.min_snipe) {
        Ok(min) if min > ours => {
            return Err(vec![LoadError::new(
                Some(manifest_path),
                format!(
                    "{}@{} needs snipe {} or newer, but this is {}; upgrade snipe (SR-RULE-PACKS decision 5)",
                    manifest.name, manifest.version, manifest.min_snipe, snipe_core::VERSION
                ),
            )]);
        }
        Ok(_) => {}
        Err(e) => errors.push(LoadError::new(Some(manifest_path.clone()), format!("`min_snipe = \"{}\"`: {e}", manifest.min_snipe))),
    }
    for l in &manifest.languages {
        if Language::from_name(l).is_none() {
            errors.push(LoadError::new(Some(manifest_path.clone()), format!("unknown language `{l}` in `languages`")));
        }
    }
    let first_party = FIRST_PARTY_PACKS.iter().find(|p| p.manifest == manifest.name).map(|p| p.short).filter(|_| first_party_origin);

    let rules = read_rules(&dir.join("rules"), &mut errors);
    for rule in &rules {
        let ns = rule.namespace();
        match first_party {
            Some(short) => {
                if ns != "graph" && namespace_pack(ns) != Some(short) {
                    errors.push(LoadError::new(
                        Some(rule.path.clone()),
                        format!("namespace `{ns}` does not belong to {} (SR-RULE-PACKS decision 4)", manifest.name),
                    ));
                }
                if rule.block.external_fixer().is_some() {
                    errors.push(LoadError::new(Some(rule.path.clone()), "first-party packs ship no external fixers (decision 12)"));
                }
            }
            None => {
                if RESERVED_NAMESPACES.contains(&ns) {
                    errors.push(LoadError::new(
                        Some(rule.path.clone()),
                        format!("namespace `{ns}` is reserved for the first-party packs (SR-RULE-FORMAT decision 1)"),
                    ));
                }
                if rule.native_id().is_some() {
                    errors.push(LoadError::new(Some(rule.path.clone()), "`native:` is accepted only in first-party packs (decision 10)"));
                }
            }
        }
    }

    let mut presets = BTreeMap::new();
    for name in &manifest.presets {
        let path = dir.join("presets").join(format!("{name}.toml"));
        match fs::read_to_string(&path) {
            Ok(text) => match toml::from_str::<PresetFile>(&text) {
                Ok(p) => {
                    // The engine's `git/*` rules are in no pack; a preset may
                    // still set them, to share `[commits]`, `[branches]` and
                    // `[pr]` (SR-CONFIG decision 11b, W-146).
                    for id in p.rules.keys().filter(|id| !(id.starts_with("git/") && crate::engine_rules::engine_rule(id).is_some())) {
                        if !rules.iter().any(|r| &r.id == id) {
                            errors.push(LoadError::new(Some(path.clone()), format!("preset `{name}` names `{id}`, which is not in this pack")));
                        }
                    }
                    for (sname, sc) in &p.scope.0 {
                        if let Err(e) = snipe_config::check_scope_name(sname) {
                            errors.push(LoadError::new(Some(path.clone()), format!("preset `{name}`: {e}")));
                        }
                        if sc.files.as_ref().is_none_or(Vec::is_empty) {
                            errors.push(LoadError::new(Some(path.clone()), format!("preset `{name}`: scope `{sname}` needs `files`")));
                        }
                        for id in sc.rules.keys() {
                            if !rules.iter().any(|r| &r.id == id) {
                                errors.push(LoadError::new(Some(path.clone()), format!("preset `{name}`: scope `{sname}` names `{id}`, which is not in this pack")));
                            }
                        }
                    }
                    for spec in &p.extends {
                        match ExtendsSpec::parse(spec) {
                            Ok(ExtendsSpec::FirstParty { preset, .. }) if preset == *name => {
                                errors.push(LoadError::new(Some(path.clone()), format!("preset `{name}` extends itself")));
                            }
                            Ok(ExtendsSpec::FirstParty { .. }) => {}
                            Ok(_) => errors.push(LoadError::new(
                                Some(path.clone()),
                                format!("preset `{name}` extends `{spec}`: a preset extends only first-party presets, `snipe:<namespace>/<preset>`"),
                            )),
                            Err(e) => errors.push(LoadError::new(Some(path.clone()), format!("preset `{name}`: {e}"))),
                        }
                    }
                    presets.insert(name.clone(), Preset { name: name.clone(), description: p.description, extends: p.extends, rules: p.rules, scope: p.scope.0 });
                }
                Err(e) => errors.push(LoadError::new(Some(path.clone()), format!("invalid preset: {}", e.message()))),
            },
            Err(_) => errors.push(LoadError::new(Some(path.clone()), format!("the manifest lists preset `{name}` but this file is missing"))),
        }
    }

    let (data, data_hash) = read_data(&dir.join("data"), &mut errors);
    if !errors.is_empty() {
        let label = format!("{}@{}", manifest.name, manifest.version);
        let mut out = vec![LoadError::new(Some(dir.to_owned()), format!("the pack {label} is refused: {} rule file problem(s) below", errors.len()))];
        out.extend(errors);
        return Err(out);
    }
    // A new list, not the parsed one's buffer reused: that holds room for
    // every whole rule, kept for as long as the pack is (W-172).
    let mut shared = Vec::with_capacity(rules.len());
    shared.extend(rules.into_iter().map(Arc::new));
    let rules = shared;
    Ok(RulePack { manifest, dir: dir.to_owned(), first_party: first_party.is_some(), rules, presets, data: Arc::new(data), data_hash })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::search::PackSearch;

    #[test]
    fn extends_specs() {
        assert_eq!(
            ExtendsSpec::parse("snipe:react/recommended"),
            Ok(ExtendsSpec::FirstParty { pack: "react", preset: "react/recommended".into() })
        );
        assert_eq!(ExtendsSpec::parse("snipe:ts/recommended"), Ok(ExtendsSpec::FirstParty { pack: "ts", preset: "ts/recommended".into() }));
        assert_eq!(ExtendsSpec::parse("snipe:py/recommended"), Ok(ExtendsSpec::FirstParty { pack: "python", preset: "py/recommended".into() }));
        assert_eq!(ExtendsSpec::parse("snipe:md/recommended"), Ok(ExtendsSpec::FirstParty { pack: "data", preset: "md/recommended".into() }));
        assert!(ExtendsSpec::parse("snipe:jss/recommended").unwrap_err().contains("did you mean `js`"));
        assert_eq!(
            ExtendsSpec::parse("snipe:sec-py/recommended"),
            Ok(ExtendsSpec::FirstParty { pack: "security-python", preset: "sec-py/recommended".into() })
        );
        assert!(ExtendsSpec::parse("snipe:sec-jss/recommended").unwrap_err().contains("did you mean `sec-js`"));
        assert_eq!(ExtendsSpec::parse("npm:@acme/x"), Ok(ExtendsSpec::Npm("@acme/x".into())));
        assert!(ExtendsSpec::parse("github:acme/x").is_err());
    }

    #[test]
    fn missing_pack_names_both_installs() {
        let m = PackSearch::missing_first_party("snipe:js/recommended", "js");
        assert!(m.contains("npm i -D @snipelint/rules-js") && m.contains("pip install snipelint-rules-js"), "{m}");
        let m = PackSearch::missing_first_party("snipe:spell/recommended", "spell");
        assert!(m.contains("npm i -D @snipelint/rules-spell") && m.contains("pip install snipelint-rules-spell"), "{m}");
        assert_eq!(ExtendsSpec::parse("snipe:spell/recommended"), Ok(ExtendsSpec::FirstParty { pack: "spell", preset: "spell/recommended".into() }));
    }

    #[test]
    fn a_one_registry_pack_names_only_that_registry() {
        let m = PackSearch::missing_first_party("snipe:ts/recommended", "ts");
        assert!(m.contains("npm only") && m.contains("npm i -D @snipelint/rules-ts") && !m.contains("pip"), "{m}");
        let m = PackSearch::missing_first_party("snipe:py/recommended", "python");
        assert!(m.contains("PyPI only") && m.contains("pip install snipelint-rules-python") && !m.contains("npm"), "{m}");
    }

    #[test]
    fn twenty_packs_on_npm_and_eighteen_on_pypi() {
        // The decider's rulings of 2026-10-24 to 2026-10-30 (L6 decision 11;
        // W-31, W-32, W-53, W-62, W-63, W-103, W-128, W-138, W-144, W-145).
        let npm: Vec<&str> = FIRST_PARTY_PACKS.iter().filter(|p| p.npm.is_some()).map(|p| p.short).collect();
        let pypi: Vec<&str> = FIRST_PARTY_PACKS.iter().filter(|p| p.pypi.is_some()).map(|p| p.short).collect();
        assert_eq!(FIRST_PARTY_PACKS.len(), 27);
        assert_eq!(
            npm,
            ["js", "ts", "react", "node", "stencil", "html", "css", "scss", "css-modules", "data", "tanstack-query", "redux-toolkit", "security-js", "security-ts", "security-html", "spell", "deps", "nextjs", "testing", "tailwind"]
        );
        assert_eq!(
            pypi,
            ["js", "react", "html", "css", "scss", "python", "data", "security-js", "security-html", "security-python", "spell", "deps", "django", "fastapi", "airflow", "numpy", "pandas", "tailwind"]
        );
        for p in FIRST_PARTY_PACKS {
            assert_eq!(Some(p.manifest), p.npm.or(p.pypi), "{}", p.short);
            if let Some(n) = p.npm {
                assert_eq!(n, format!("@snipelint/rules-{}", p.short));
            }
            if let Some(d) = p.pypi {
                assert_eq!(d, format!("snipelint-rules-{}", p.short));
            }
        }
        // Every namespace a first-party pack owns maps to a pack in the table.
        for ns in FIRST_PARTY_NAMESPACES {
            let short = namespace_pack(ns).unwrap();
            assert!(FIRST_PARTY_PACKS.iter().any(|p| p.short == short), "{ns}");
            assert!(RESERVED_NAMESPACES.contains(ns), "{ns} is reserved");
        }
        // Every pack owns at least one namespace.
        for p in FIRST_PARTY_PACKS {
            assert!(FIRST_PARTY_NAMESPACES.iter().any(|ns| namespace_pack(ns) == Some(p.short)), "{}", p.short);
        }
    }

    #[test]
    fn every_pack_folder_loads_as_its_first_party_pack() {
        let packs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packs");
        let mut folders: Vec<String> = fs::read_dir(&packs).unwrap().flatten().filter(|e| e.path().is_dir()).map(|e| e.file_name().to_string_lossy().into_owned()).collect();
        folders.sort();
        let mut table: Vec<&str> = FIRST_PARTY_PACKS.iter().map(|p| p.short).collect();
        table.sort();
        assert_eq!(folders, table, "packs/ and FIRST_PARTY_PACKS name the same packs");
        let mut loaded = BTreeMap::new();
        for p in FIRST_PARTY_PACKS {
            let pack = load_pack(&packs.join(p.short)).unwrap_or_else(|e| panic!("{}: {e:?}", p.short));
            assert_eq!(pack.manifest.name, p.manifest);
            assert!(pack.first_party, "{}", p.short);
            loaded.insert(p.short, pack);
        }
        // A preset extends only presets that exist, in packs published on
        // every registry its own pack is (decision 3): `sec-ts` on npm needs
        // `sec-js` on npm, `sec-html` on both needs `html` on both.
        for p in FIRST_PARTY_PACKS {
            for preset in loaded[p.short].presets.values() {
                for spec in &preset.extends {
                    let Ok(ExtendsSpec::FirstParty { pack: other, preset: name }) = ExtendsSpec::parse(spec) else {
                        panic!("{}: `{spec}` is not a first-party preset", preset.name)
                    };
                    let o = first_party(other);
                    assert!(p.npm.is_none() || o.npm.is_some(), "{} extends {spec}, which is not on npm", preset.name);
                    assert!(p.pypi.is_none() || o.pypi.is_some(), "{} extends {spec}, which is not on PyPI", preset.name);
                    assert!(loaded[other].presets.contains_key(&name), "{} extends {spec}, which {other} does not have", preset.name);
                }
            }
        }
    }

    #[test]
    fn a_preset_extends_only_first_party_presets() {
        let dir = std::env::temp_dir().join(format!("snipe-preset-extends-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("presets/acme")).unwrap();
        fs::write(dir.join("snipe-pack.toml"), "name = \"acme\"\nversion = \"1.0.0\"\nmin_snipe = \"0.1.0\"\nlanguages = [\"javascript\"]\npresets = [\"acme/a\", \"acme/b\"]\n").unwrap();
        fs::write(dir.join("presets/acme/a.toml"), "extends = [\"npm:@acme/other\"]\n").unwrap();
        fs::write(dir.join("presets/acme/b.toml"), "extends = [\"snipe:acme/b\"]\n").unwrap();
        let e: Vec<String> = load_pack(&dir).unwrap_err().into_iter().map(|e| e.message).collect();
        assert!(e.iter().any(|m| m.contains("extends only first-party presets")), "{e:?}");
        assert!(e.iter().any(|m| m.contains("no first-party pack has the namespace `acme`")), "{e:?}");
        let _ = fs::remove_dir_all(&dir);
    }
}
