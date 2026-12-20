//! One rule file: the template of SR-RULE-FORMAT, parsed and checked.

use crate::LoadError;
use crate::markdown::{Piece, scan};
use snipe_cache::{Key, hash_bytes};
use snipe_core::{FixClass, FixException, Language, Severity};
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// Namespaces reserved for the first-party packs and the engine
/// (SR-RULE-FORMAT decision 1).
pub const RESERVED_NAMESPACES: &[&str] = &[
    "js", "ts", "react", "node", "stencil", "py", "json", "yaml", "toml", "md", "data", "css", "html", "graph", "format",
    "snipe", "tanstack-query", "redux-toolkit", "sec-js", "sec-ts", "sec-html", "sec-py", "scss", "css-modules", "spell", "deps", "next",
    "django", "fastapi", "airflow", "numpy", "pandas", "testing", "tailwind",
];

/// The namespaces of the four security packs: a rule in one must carry
/// `security:` (SR-RULE-FORMAT decision 2a).
pub const SECURITY_NAMESPACES: &[&str] = &["sec-js", "sec-ts", "sec-html", "sec-py"];

/// The OWASP Top 10:2025 categories, for `rules --security-coverage`
/// (SR-CLI-MCP decision 1).
pub const OWASP_TOP_10_2025: &[(&str, &str)] = &[
    ("A01:2025", "Broken Access Control"),
    ("A02:2025", "Security Misconfiguration"),
    ("A03:2025", "Software Supply Chain Failures"),
    ("A04:2025", "Cryptographic Failures"),
    ("A05:2025", "Injection"),
    ("A06:2025", "Insecure Design"),
    ("A07:2025", "Authentication Failures"),
    ("A08:2025", "Software or Data Integrity Failures"),
    ("A09:2025", "Security Logging and Alerting Failures"),
    ("A10:2025", "Mishandling of Exceptional Conditions"),
];

/// How bad a security finding is (SR-RULE-FORMAT decision 2a). SARIF's
/// `security-severity` is its score.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum SecuritySeverity {
    Low,
    Medium,
    High,
}

impl SecuritySeverity {
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "high" => Some(SecuritySeverity::High),
            "medium" => Some(SecuritySeverity::Medium),
            "low" => Some(SecuritySeverity::Low),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            SecuritySeverity::High => "high",
            SecuritySeverity::Medium => "medium",
            SecuritySeverity::Low => "low",
        }
    }

    /// The score GitHub code scanning ranks by (`security-severity`): it
    /// reads 7.0–8.9 as high, 4.0–6.9 as medium and 0.1–3.9 as low.
    pub fn score(self) -> &'static str {
        match self {
            SecuritySeverity::High => "8.0",
            SecuritySeverity::Medium => "5.0",
            SecuritySeverity::Low => "2.0",
        }
    }
}

/// A rule's `security:` metadata: the CWE ids and OWASP Top 10 categories it
/// maps to, and how severe a finding is (SR-RULE-FORMAT decision 2a).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Security {
    pub cwe: Vec<u32>,
    /// `A01:2025` … `A10:2025`.
    pub owasp: Vec<String>,
    pub severity: SecuritySeverity,
}

impl Security {
    /// `(CWE-78)` or `(CWE-614, CWE-1004)`; empty without a CWE.
    pub fn cwe_label(&self) -> String {
        if self.cwe.is_empty() {
            return String::new();
        }
        format!("({})", self.cwe.iter().map(|c| format!("CWE-{c}")).collect::<Vec<_>>().join(", "))
    }

    /// The tags SARIF carries: `security`, `external/cwe/cwe-<n>` and
    /// `external/owasp/<category>`.
    pub fn sarif_tags(&self) -> Vec<String> {
        let mut out = vec!["security".to_owned()];
        out.extend(self.cwe.iter().map(|c| format!("external/cwe/cwe-{c}")));
        out.extend(self.owasp.iter().map(|o| format!("external/owasp/{o}")));
        out
    }

    /// `rules --tag`: `security`, `cwe:<n>`, or `owasp:<category>` (`A05`
    /// matches `A05:2025`).
    pub fn matches_tag(&self, tag: &str) -> bool {
        let tag = tag.trim();
        if tag.eq_ignore_ascii_case("security") {
            return true;
        }
        if let Some(n) = tag.strip_prefix("cwe:").or_else(|| tag.strip_prefix("CWE-")) {
            return n.trim_start_matches("CWE-").parse::<u32>().is_ok_and(|n| self.cwe.contains(&n));
        }
        if let Some(c) = tag.strip_prefix("owasp:") {
            return self.owasp.iter().any(|o| o.eq_ignore_ascii_case(c) || o.split(':').next().is_some_and(|x| x.eq_ignore_ascii_case(c)));
        }
        false
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct SecurityFm {
    #[serde(default)]
    cwe: Vec<u32>,
    #[serde(default)]
    owasp: Vec<String>,
    severity: Option<String>,
}

/// The skills a `fix_skill:` may name: those snipe ships
/// (SR-AGENT-SURFACES; L4 decision 10).
pub const KNOWN_SKILLS: &[&str] = &[
    "snipe-author-rule",
    "snipe-ci-triage",
    "snipe-debug-rule",
    "snipe-explain",
    "snipe-fix",
    "snipe-migrate",
    "snipe-pack",
    "snipe-port-rule",
    "snipe-review",
    "snipe-rules-from-reviews",
    "snipe-setup",
    "snipe-suppress",
    "snipe-upgrade",
    "snipe-write",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Scope {
    #[default]
    File,
    Project,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Stability {
    Stable,
    #[default]
    Preview,
}

/// A typed rule option (SR-LINTER decision 5).
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OptionSpec {
    #[serde(rename = "type")]
    pub kind: String,
    pub default: Option<serde_json::Value>,
    pub description: Option<String>,
}

const OPTION_TYPES: &[&str] = &["string", "string[]", "number", "number[]", "integer", "boolean", "object", "call[]"];

impl OptionSpec {
    /// Whether `value` has this option's type.
    pub fn accepts(&self, value: &serde_json::Value) -> bool {
        use serde_json::Value as V;
        match (self.kind.as_str(), value) {
            ("string", V::String(_)) | ("boolean", V::Bool(_)) | ("number", V::Number(_)) | ("object", V::Object(_)) => true,
            ("integer", V::Number(n)) => n.is_i64() || n.is_u64(),
            ("string[]", V::Array(a)) => a.iter().all(|v| v.is_string()),
            ("number[]", V::Array(a)) => a.iter().all(|v| v.is_number()),
            ("call[]", v) => crate::calls::parse_call_items(v).is_ok(),
            (crate::calls::MODE_KIND, V::String(s)) => s == "extend" || s == "replace",
            _ => false,
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum OneOrMany {
    One(String),
    Many(Vec<String>),
}

/// The frontmatter as written. Unknown fields are a load error
/// (SR-RULE-FORMAT decision 2).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Frontmatter {
    id: Option<String>,
    title: Option<String>,
    languages: Option<Vec<String>>,
    scope: Option<String>,
    /// SR-LAW-13 decision 3: the rule's finding is about the whole file, and
    /// is drawn as a marker on line 1 with no underline.
    #[serde(default)]
    file_wide: bool,
    #[serde(default)]
    files: Vec<String>,
    #[serde(default)]
    exclude: Vec<String>,
    severity: Option<String>,
    fix: Option<String>,
    fix_reason: Option<String>,
    fix_skill: Option<String>,
    fix_exception: Option<String>,
    fix_pending: Option<String>,
    on_edit: Option<bool>,
    fix_target: Option<FixTargetFm>,
    finding_target: Option<FindingTargetFm>,
    stability: Option<String>,
    host: Option<String>,
    invariant: Option<OneOrMany>,
    #[serde(default)]
    options: BTreeMap<String, OptionSpec>,
    #[serde(default)]
    ported_from: Vec<String>,
    #[serde(default)]
    tags: Vec<String>,
    security: Option<SecurityFm>,
    since: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct FixTargetFm {
    python: Option<String>,
    browsers: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct FindingTargetFm {
    python: Option<PythonRangeFm>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct PythonRangeFm {
    from: Option<String>,
    below: Option<String>,
}

/// The target versions a rule's finding applies to (SR-RULE-FORMAT decision
/// 2d): Python `from` (inclusive) and/or `below` (exclusive).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FindingTarget {
    pub from: Option<Vec<u64>>,
    pub below: Option<Vec<u64>>,
}

impl FindingTarget {
    /// Whether `target` is inside the range.
    pub fn admits(&self, target: &[u64]) -> bool {
        let part = |v: &[u64], i: usize| v.get(i).copied().unwrap_or(0);
        let cmp = |a: &[u64], b: &[u64]| {
            (0..a.len().max(b.len())).map(|i| part(a, i).cmp(&part(b, i))).find(|o| o.is_ne()).unwrap_or(std::cmp::Ordering::Equal)
        };
        self.from.as_ref().is_none_or(|f| cmp(target, f).is_ge()) && self.below.as_ref().is_none_or(|b| cmp(target, b).is_lt())
    }

    /// `python >= 3.7, < 3.10`.
    pub fn label(&self) -> String {
        let dotted = |v: &[u64]| v.iter().map(u64::to_string).collect::<Vec<_>>().join(".");
        let mut parts = Vec::new();
        if let Some(f) = &self.from {
            parts.push(format!(">= {}", dotted(f)));
        }
        if let Some(b) = &self.below {
            parts.push(format!("< {}", dotted(b)));
        }
        format!("python {}", parts.join(", "))
    }
}

/// The version a rule's fix is safe from (SR-RULE-FORMAT decision 2c):
/// its `auto` findings stay `auto` only where the resolved target
/// (SR-CONFIG decision 11f) meets it, and are `suggest` elsewhere.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FixTarget {
    /// The oldest Python the fix is safe on, `[3, 9]`.
    Python(Vec<u64>),
    /// A feature id of snipe's browser-support table
    /// (`@snipelint/data-browsers`): safe where every target browser
    /// supports it unprefixed.
    Browsers(String),
}

impl FixTarget {
    /// `python 3.9` or `browsers <feature>`.
    pub fn label(&self) -> String {
        match self {
            FixTarget::Python(v) => format!("python {}", v.iter().map(u64::to_string).collect::<Vec<_>>().join(".")),
            FixTarget::Browsers(f) => format!("browsers `{f}`"),
        }
    }
}

/// A JSON value kept as its compact text, read back on demand. A pack's
/// `match:` trees are read when a rule is compiled or explained, and held
/// for every rule a pack ships for the life of the process: as text they
/// take a tenth of the memory a parsed tree does (W-172).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Json(Box<str>);

impl Json {
    pub fn new(value: &serde_json::Value) -> Json {
        Json(value.to_string().into_boxed_str())
    }

    /// The value, parsed again from the text [`Json::new`] wrote.
    pub fn value(&self) -> serde_json::Value {
        serde_json::from_str(&self.0).expect("Json holds text serde_json wrote")
    }
}

/// A `match:` rule's `at:` (SR-RULE-FORMAT decision 3g): which part of the
/// match the finding covers. `at: $NAME` is a capture alone; the map form
/// `{ capture: $NAME, regex: '…' }` narrows to the regex's first match in
/// that capture's text (or the match's, without `capture:`), to its first
/// group when it has one. A regex that does not match flags the capture.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct At {
    /// `$NAME` or `$$$NAME`, with its sigil.
    pub capture: Option<String>,
    /// Compiled with the rule (`snipe-match`), so a bad one is a load error.
    pub regex: Option<String>,
}

/// The four forms of a `snipe` block (SR-RULE-FORMAT decision 3).
#[derive(Clone, Debug, PartialEq)]
pub enum BlockKind {
    /// An ast-grep rule, plus its optional `constraints`, `utils` and
    /// snipe's semantic `where` predicates.
    Match {
        rule: Json,
        constraints: Option<Json>,
        utils: Option<Json>,
        predicates: Option<serde_json::Value>,
        /// `type:`, the type questions (decision 3f; SR-TYPES); boxed, as
        /// few rules have one.
        types: Option<Box<serde_json::Value>>,
        /// `auto_when:`, an ast-grep rule on the matched node: an `auto`
        /// rule's finding stays `auto` only where it holds, and is
        /// `suggest` elsewhere (SR-LAW-4 decision 2).
        auto_when: Option<Box<serde_json::Value>>,
        /// `transform:`, ast-grep's own: new captures computed from others
        /// (`replace`, `substring`, `convert`) for the `fix:` template
        /// (SR-RULE-FORMAT decision 3b; W-162).
        transform: Option<Box<serde_json::Value>>,
        /// `at:`, the part of the match that is the finding's range
        /// (decision 3g; SR-LAW-13 decision 1): a capture, a regex within
        /// it, or both. The fix still replaces the match.
        at: Option<At>,
    },
    /// Kept as text, like `match:`: read back when the rule is compiled.
    Graph(Json),
    Target { target: Json, assert: Json },
    Native(String),
}

/// A rule's `message:` (SR-LAW-12 decision 1): three templates, each filled
/// from the match with `$CAPTURE` interpolation. A `native:` rule's `what` is
/// the engine's own text for each finding, so its `message:` carries the
/// other two (W-201, SR-RULE-FORMAT decision 3).
#[derive(Clone, Debug, PartialEq)]
pub enum Message {
    Parts { what: String, why: String, after_fix: String },
    /// A `native:` rule's `why` and `after_fix`; `what` comes from the engine.
    Native { why: String, after_fix: String },
}

impl Message {
    /// The templates to fill, in order `what`, `why`, `after_fix`; a native
    /// rule's `what` is empty here, as the engine writes it per finding.
    pub fn parts(&self) -> Option<[&str; 3]> {
        match self {
            Message::Parts { what, why, after_fix } => Some([what, why, after_fix]),
            Message::Native { why, after_fix } => Some(["", why, after_fix]),
        }
    }

    /// Fill the templates with `fill` (a match's interpolation): the
    /// joined line and its parts.
    pub fn render(&self, fill: impl Fn(&str) -> String) -> (String, Option<snipe_core::MessageParts>) {
        let [what, why, after_fix] = self.parts().expect("every message has its parts");
        let p = snipe_core::MessageParts::new(fill(what), fill(why), fill(after_fix));
        (p.joined(), Some(p))
    }

    /// A native rule's finding: the engine's text as `what`, the rule's own
    /// `why` and `after_fix` (W-201).
    pub fn native(&self, what: String) -> (String, Option<snipe_core::MessageParts>) {
        let [_, why, after_fix] = self.parts().expect("every message has its parts");
        let p = snipe_core::MessageParts::new(what, why, after_fix);
        (p.joined(), Some(p))
    }

    /// The text to show where one string is wanted (a rule's page): the
    /// three parts joined; a native rule's `what` is named, not written.
    pub fn text(&self) -> String {
        match self {
            Message::Parts { what, why, after_fix } => snipe_core::MessageParts::new(what, why, after_fix).joined(),
            Message::Native { why, after_fix } => snipe_core::MessageParts::new("(the engine's text for each finding)", why, after_fix).joined(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Block {
    pub kind: BlockKind,
    pub message: Option<Message>,
    pub fix: Option<serde_json::Value>,
}

impl Block {
    /// An `external` fixer command, if the fix is one.
    pub fn external_fixer(&self) -> Option<&str> {
        self.fix.as_ref()?.get("external")?.as_str()
    }

    /// The labels of a `fix: { choices: [...] }`, in order (SR-LAW-4
    /// decision 4); empty for any other fix.
    pub fn choice_labels(&self) -> Vec<String> {
        let Some(list) = self.fix.as_ref().and_then(|f| f.get("choices")).and_then(|c| c.as_array()) else { return Vec::new() };
        list.iter().filter_map(|c| c.get("label").and_then(|l| l.as_str()).map(str::to_owned)).collect()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExampleKind {
    Dont,
    Do,
    Fixed,
}

/// One fenced example. The info string is `<tag> [path=<file>]
/// [options=<json>]`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Snippet {
    pub code: String,
    pub path: Option<String>,
    /// Options the example runs with, over the rule's defaults
    /// (`options={"max":3}`, compact JSON): a threshold rule's Don't needs
    /// a limit a snippet can exceed.
    pub options: BTreeMap<String, serde_json::Value>,
    /// The Python target the example runs under (`python=3.10`): the
    /// tester has no `pyproject.toml`, so a rule gated on the target
    /// (SR-RULE-FORMAT decision 2d) names one.
    pub python: Option<String>,
    /// 1-based line of the fence in the rule file.
    pub line: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LanguageExamples {
    pub language: Language,
    pub donts: Vec<Snippet>,
    pub dos: Vec<Snippet>,
    pub fixed: Vec<Snippet>,
    /// `#### Fixed (<label>)` blocks: what each labelled choice gives
    /// (SR-LAW-4 decision 11), in file order.
    pub choices: Vec<(String, Snippet)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Example {
    pub language: Language,
    pub kind: ExampleKind,
    pub snippet: Snippet,
}

/// One edge case from `<name>.cases.md` (SR-RULE-FORMAT decision 6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Case {
    pub title: String,
    pub language: Language,
    pub input: Snippet,
    /// `line:col rule-id` lines; empty is `(none)`.
    pub expect: Vec<String>,
    pub fixed: Option<String>,
}

/// A parsed, checked rule file.
/// A rule's examples or cases, read from its file when first asked for. A
/// pack's rules are held for the life of a process and a `check` never
/// reads these; parsed and kept, they were the largest part of a rule's
/// memory (W-172). A list built in memory is held as it is.
#[derive(Clone, Debug)]
pub struct OnDemand<T> {
    cell: std::sync::OnceLock<Vec<T>>,
    from: Option<(PathBuf, Reader<T>)>,
}

/// How an [`OnDemand`] list is read from its file.
type Reader<T> = fn(&Path) -> Vec<T>;

impl<T> OnDemand<T> {
    /// Read from `path` by `read` the first time the list is asked for; a
    /// file that no longer reads gives an empty list.
    pub fn later(path: PathBuf, read: fn(&Path) -> Vec<T>) -> OnDemand<T> {
        OnDemand { cell: std::sync::OnceLock::new(), from: Some((path, read)) }
    }
}

impl<T> From<Vec<T>> for OnDemand<T> {
    fn from(v: Vec<T>) -> OnDemand<T> {
        OnDemand { cell: std::sync::OnceLock::from(v), from: None }
    }
}

impl<T> Default for OnDemand<T> {
    fn default() -> OnDemand<T> {
        Vec::new().into()
    }
}

impl<T> std::ops::Deref for OnDemand<T> {
    type Target = Vec<T>;
    fn deref(&self) -> &Vec<T> {
        self.cell.get_or_init(|| self.from.as_ref().map(|(p, read)| read(p)).unwrap_or_default())
    }
}

impl<T> std::ops::DerefMut for OnDemand<T> {
    fn deref_mut(&mut self) -> &mut Vec<T> {
        let _ = std::ops::Deref::deref(self);
        self.from = None;
        self.cell.get_mut().expect("read just above")
    }
}

impl<'a, T> IntoIterator for &'a OnDemand<T> {
    type Item = &'a T;
    type IntoIter = std::slice::Iter<'a, T>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

/// A rule file's examples, read again from the file.
pub fn examples_of(path: &Path) -> Vec<LanguageExamples> {
    std::fs::read_to_string(path).ok().and_then(|text| parse_rule(path, &text, None).ok()).map(|r| r.examples.to_vec()).unwrap_or_default()
}

/// A `.cases.md` file's cases, read again.
pub fn cases_of(path: &Path) -> Vec<Case> {
    std::fs::read_to_string(path).ok().and_then(|text| parse_cases(path, &text).ok()).unwrap_or_default()
}

#[derive(Clone, Debug)]
pub struct RuleFile {
    pub path: PathBuf,
    pub id: String,
    pub title: String,
    pub languages: Vec<Language>,
    pub scope: Scope,
    /// `file_wide: true` (SR-LAW-13 decision 3): the finding is of the file
    /// as a whole, drawn at line 1 with an empty range.
    pub file_wide: bool,
    pub files: Vec<String>,
    pub exclude: Vec<String>,
    pub severity: Severity,
    pub fix: FixClass,
    pub fix_reason: Option<String>,
    pub fix_skill: Option<String>,
    /// A `manual` rule's named exception (SR-LAW-4 decision 5); a rule of
    /// another class may carry one for its findings that drop to `manual`.
    pub fix_exception: Option<FixException>,
    /// A `manual` rule W-156 has not yet moved up the ladder: what it waits
    /// for. Stands in for `fix_exception` until the move lands.
    pub fix_pending: Option<String>,
    /// Whether the rule's `auto` fix runs on save and from the per-edit
    /// agent hook (SR-RULE-FORMAT decision 2b); `true` unless the rule
    /// says `on_edit: false`. A project overrides it (SR-CONFIG 11e).
    pub on_edit: bool,
    /// `fix_target:` (SR-RULE-FORMAT decision 2c).
    pub fix_target: Option<FixTarget>,
    /// `finding_target:` (SR-RULE-FORMAT decision 2d): the targets the
    /// rule's finding applies to; the rule is quiet elsewhere.
    pub finding_target: Option<FindingTarget>,
    pub stability: Stability,
    pub host: Option<Language>,
    pub invariants: Vec<String>,
    pub options: BTreeMap<String, OptionSpec>,
    pub ported_from: Vec<String>,
    pub tags: Vec<String>,
    /// CWE, OWASP and severity (SR-RULE-FORMAT decision 2a).
    pub security: Option<Security>,
    pub since: Option<String>,
    pub summary: String,
    pub why: String,
    pub block: Block,
    pub steps: Vec<String>,
    pub examples: OnDemand<LanguageExamples>,
    pub cases: OnDemand<Case>,
    /// Hash of the rule file and its sidecar: part of the rule-set key.
    pub hash: Key,
}

impl RuleFile {
    pub fn namespace(&self) -> &str {
        self.id.split_once('/').map(|(ns, _)| ns).unwrap_or(&self.id)
    }

    pub fn native_id(&self) -> Option<&str> {
        match &self.block.kind {
            BlockKind::Native(id) => Some(id),
            _ => None,
        }
    }

    pub fn examples_for(&self, language: Language) -> Option<&LanguageExamples> {
        self.examples.iter().find(|e| e.language == language)
    }

    /// The options a rule runs with when config sets none.
    pub fn default_options(&self) -> BTreeMap<String, serde_json::Value> {
        self.options.iter().filter_map(|(k, v)| v.default.clone().map(|d| (k.clone(), d))).collect()
    }
}

/// Split `---` frontmatter from the body. Returns (frontmatter, body, the
/// body's 1-based first line).
fn split_frontmatter(text: &str) -> Option<(&str, &str, usize)> {
    let rest = text.strip_prefix("---\n").or_else(|| text.strip_prefix("---\r\n"))?;
    let mut offset = 0;
    for line in rest.split_inclusive('\n') {
        if line.trim_end() == "---" {
            let fm = &rest[..offset];
            let body = &rest[offset + line.len()..];
            let body_line = 1 + text[..text.len() - body.len()].matches('\n').count() + 1;
            return Some((fm, body, body_line - 1));
        }
        offset += line.len();
    }
    None
}

fn line_of(body: &str, offset: usize, body_line: usize) -> usize {
    body_line + body[..offset.min(body.len())].matches('\n').count()
}

/// A fence's tag, its `path=`, its `options=` and its `python=` target.
type FenceInfo = (String, Option<String>, BTreeMap<String, serde_json::Value>, Option<String>);

/// Parse the info string of an example fence: `<tag> [path=<file>]
/// [options=<json>]`. Options that are not a JSON object are an error.
fn fence_info(info: &str) -> Result<FenceInfo, String> {
    let mut parts = info.split_whitespace();
    let tag = parts.next().unwrap_or_default().to_owned();
    let rest: Vec<&str> = parts.collect();
    let path = rest.iter().find_map(|p| p.strip_prefix("path=").map(|s| s.trim_matches('"').to_owned()));
    let options = match rest.iter().find_map(|p| p.strip_prefix("options=")) {
        None => BTreeMap::new(),
        Some(json) => serde_json::from_str(json).map_err(|e| format!("`options=` must be a compact JSON object (no spaces): {e}"))?,
    };
    let python = rest.iter().find_map(|p| p.strip_prefix("python=").map(|s| s.trim_matches('"').to_owned()));
    if let Some(p) = &python
        && snipe_config::parse_python_target(p).is_none()
    {
        return Err(format!("`python={p}` is not a version; write it as `python=3.10`"));
    }
    Ok((tag, path, options, python))
}

fn normalise_kind(heading: &str) -> Option<ExampleKind> {
    match heading.trim().replace('’', "'").to_ascii_lowercase().as_str() {
        "don't" | "dont" => Some(ExampleKind::Dont),
        "do" => Some(ExampleKind::Do),
        "fixed" => Some(ExampleKind::Fixed),
        _ => None,
    }
}

/// Rule files are YAML 1.2, as ast-grep reads them: `n`, `on` and `yes`
/// are strings, never booleans. A key written twice in one mapping is an
/// error: YAML would otherwise keep the last one silently.
fn yaml_options() -> serde_saphyr::Options {
    let mut options = serde_saphyr::Options::default();
    options.strict_booleans = true;
    options.duplicate_keys = serde_saphyr::DuplicateKeyPolicy::Error;
    options.merge_keys = serde_saphyr::MergeKeyPolicy::AsOrdinary;
    options.reject_unsupported_tags = true;
    options
}

pub(crate) fn yaml<'de, T: Deserialize<'de>>(text: &'de str) -> Result<T, serde_saphyr::Error> {
    serde_saphyr::from_str_with_options(text, yaml_options())
}

fn yaml_value(text: &str) -> Result<serde_json::Value, String> {
    yaml::<serde_json::Value>(text).map_err(|e| e.to_string())
}

const BLOCK_KEYS: &[&str] =
    &["match", "at", "constraints", "utils", "transform", "where", "type", "auto_when", "graph", "target", "assert", "native", "message", "fix"];

const MESSAGE_KEYS: &[&str] = &["what", "why", "after_fix"];

/// A block's `message:` (SR-LAW-12 decision 1): a mapping of `what`, `why`
/// and `after_fix`, each a non-empty string. A `native:` rule's is `why` and
/// `after_fix` alone: the engine writes `what` for each finding (W-201).
fn parse_message(value: serde_json::Value, native: bool) -> Result<Message, String> {
    if native {
        let serde_json::Value::Object(mut m) = value else {
            return Err("a `native:` rule's `message:` must be a mapping of `why` and `after_fix` (L12; the engine writes `what`)".into());
        };
        if m.contains_key("what") {
            return Err("a `native:` rule's `message:` takes no `what`: the engine writes it for each finding; give `why` and `after_fix`".into());
        }
        for key in m.keys() {
            if !MESSAGE_KEYS.contains(&key.as_str()) {
                let near = snipe_config::did_you_mean(key, MESSAGE_KEYS.iter().copied()).map(|n| format!("; did you mean `{n}`?")).unwrap_or_default();
                return Err(format!("unknown key `{key}` in `message:`{near}"));
            }
        }
        let mut part = |name: &str| -> Result<String, String> {
            match m.remove(name) {
                Some(serde_json::Value::String(s)) if !s.trim().is_empty() => Ok(s),
                Some(serde_json::Value::String(_)) => Err(format!("`message:` `{name}` is empty (L12 needs `why` and `after_fix` on a native rule)")),
                Some(_) => Err(format!("`message:` `{name}` must be a string")),
                None => Err(format!("`message:` is missing `{name}` (L12 needs `why` and `after_fix` on a native rule)")),
            }
        };
        return Ok(Message::Native { why: part("why")?, after_fix: part("after_fix")? });
    }
    match value {
        serde_json::Value::String(_) => {
            Err("`message:` must be a mapping of `what`, `why` and `after_fix` (L12: what's off, the actual issue, what fixing it does)".into())
        }
        serde_json::Value::Object(mut m) => {
            for key in m.keys() {
                if !MESSAGE_KEYS.contains(&key.as_str()) {
                    let near = snipe_config::did_you_mean(key, MESSAGE_KEYS.iter().copied()).map(|n| format!("; did you mean `{n}`?")).unwrap_or_default();
                    return Err(format!("unknown key `{key}` in `message:`{near}"));
                }
            }
            let mut part = |name: &str| -> Result<String, String> {
                match m.remove(name) {
                    Some(serde_json::Value::String(s)) if !s.trim().is_empty() => Ok(s),
                    Some(serde_json::Value::String(_)) => Err(format!("`message:` `{name}` is empty (L12 needs all three of `what`, `why` and `after_fix`)")),
                    Some(_) => Err(format!("`message:` `{name}` must be a string")),
                    None => Err(format!("`message:` is missing `{name}` (L12 needs all three of `what`, `why` and `after_fix`)")),
                }
            };
            Ok(Message::Parts { what: part("what")?, why: part("why")?, after_fix: part("after_fix")? })
        }
        _ => Err("`message:` must be a mapping of `what`, `why` and `after_fix`".into()),
    }
}

/// `$NAME` or `$$$NAME`: upper-case letters, digits and `_`, not starting
/// with a digit.
fn is_capture_name(s: &str) -> bool {
    let name = s.strip_prefix("$$$").or_else(|| s.strip_prefix('$')).unwrap_or("");
    !name.is_empty() && !name.starts_with(|c: char| c.is_ascii_digit()) && name.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
}

fn parse_block(code: &str) -> Result<Block, String> {
    let value = yaml_value(code)?;
    let serde_json::Value::Object(mut map) = value else {
        return Err("the snipe block must be a YAML mapping".into());
    };
    for key in map.keys() {
        if !BLOCK_KEYS.contains(&key.as_str()) {
            let near = snipe_config::did_you_mean(key, BLOCK_KEYS.iter().copied())
                .map(|n| format!("; did you mean `{n}`?"))
                .unwrap_or_default();
            return Err(format!("unknown key `{key}` in the snipe block{near}"));
        }
    }
    let forms: Vec<&str> = ["match", "graph", "target", "native"].into_iter().filter(|k| map.contains_key(*k)).collect();
    if forms.len() != 1 {
        return Err(format!(
            "the snipe block takes exactly one of `match:`, `graph:`, `target:` + `assert:` or `native:` (found {})",
            if forms.is_empty() { "none".to_owned() } else { forms.join(", ") }
        ));
    }
    // Each value is taken out of the parsed block, not copied (W-172); a key
    // taken is not looked at again below.
    let at = match map.remove("at") {
        None => None,
        Some(_) if forms[0] != "match" => return Err("`at:` only goes with `match:`".into()),
        Some(serde_json::Value::String(s)) if is_capture_name(&s) => Some(At { capture: Some(s), regex: None }),
        Some(serde_json::Value::Object(mut o)) => {
            let capture = match o.remove("capture") {
                None => None,
                Some(serde_json::Value::String(s)) if is_capture_name(&s) => Some(s),
                Some(_) => return Err("`at:`'s `capture:` names one capture of the match, as `$NAME` or `$$$NAME`".into()),
            };
            let regex = match o.remove("regex") {
                None => None,
                Some(serde_json::Value::String(s)) => Some(s),
                Some(_) => return Err("`at:`'s `regex:` is a regex, as a string".into()),
            };
            if let Some(k) = o.keys().next() {
                return Err(format!("`at:` takes `capture:` and `regex:`, not `{k}:`"));
            }
            if capture.is_none() && regex.is_none() {
                return Err("`at:` needs `capture:`, `regex:` or both".into());
            }
            Some(At { capture, regex })
        }
        Some(_) => return Err("`at:` names one capture of the match, as `$NAME` or `$$$NAME`, or is a map of `capture:` and `regex:` (SR-LAW-13: the finding covers that part)".into()),
    };
    let kind = match forms[0] {
        "match" => BlockKind::Match {
            rule: Json::new(&map.remove("match").unwrap()),
            constraints: map.remove("constraints").as_ref().map(Json::new),
            utils: map.remove("utils").as_ref().map(Json::new),
            predicates: map.remove("where"),
            types: map.remove("type").map(Box::new),
            auto_when: map.remove("auto_when").map(Box::new),
            transform: map.remove("transform").map(Box::new),
            at,
        },
        "graph" => BlockKind::Graph(Json::new(&map.remove("graph").unwrap())),
        "target" => BlockKind::Target {
            target: Json::new(&map.remove("target").unwrap()),
            assert: Json::new(&map.remove("assert").ok_or("`target:` needs `assert:`")?),
        },
        _ => BlockKind::Native(
            map.remove("native").and_then(|v| v.as_str().map(str::to_owned)).ok_or("`native:` takes the id of an engine rule")?,
        ),
    };
    if !matches!(kind, BlockKind::Match { .. }) {
        for k in ["constraints", "utils", "transform", "where", "type", "auto_when"] {
            if map.contains_key(k) {
                return Err(format!("`{k}:` only goes with `match:`"));
            }
        }
    }
    if !matches!(kind, BlockKind::Target { .. }) && map.contains_key("assert") {
        return Err("`assert:` only goes with `target:`".into());
    }
    let native = matches!(kind, BlockKind::Native(_));
    let message = match map.remove("message") {
        None if native => return Err("a `native:` rule needs a `message:` with `why` and `after_fix` (L12; the engine writes `what`)".into()),
        None => return Err("the snipe block needs a `message:`".into()),
        Some(v) => Some(parse_message(v, native)?),
    };
    Ok(Block { kind, message, fix: map.remove("fix") })
}

/// Parse and check a rule file. Every problem is returned, so `snipe
/// rules lint` can list them all at once.
pub fn parse_rule(path: &Path, text: &str, expected_id: Option<&str>) -> Result<RuleFile, Vec<LoadError>> {
    let mut errors = Vec::new();
    let err = |errors: &mut Vec<LoadError>, line: usize, msg: String, why: &str, after: &str| errors.push(LoadError::at(path, line, msg, why, after));

    let Some((fm_text, body, body_line)) = split_frontmatter(text) else {
        return Err(vec![LoadError::at(
            path,
            1,
            "a rule file starts with `---` frontmatter",
            "the id, title, languages and fix are read from the frontmatter, so a file without it is not a rule",
            "the file loads as a rule",
        )]);
    };
    let fm: Frontmatter = match yaml(fm_text) {
        Ok(fm) => fm,
        Err(e) => {
            let msg = e.to_string();
            let msg = if msg.contains("unknown field") {
                let valid = [
                    "id", "title", "languages", "scope", "file_wide", "files", "exclude", "severity", "fix", "fix_reason", "fix_skill",
                    "fix_exception", "fix_pending", "on_edit", "fix_target", "finding_target", "stability", "host", "invariant", "options", "ported_from", "tags", "security", "since",
                ];
                let unknown = msg.split('`').nth(1).unwrap_or_default();
                let near = snipe_config::did_you_mean(unknown, valid).map(|n| format!("; did you mean `{n}`?")).unwrap_or_default();
                format!("unknown frontmatter field `{unknown}`{near}")
            } else {
                format!("invalid frontmatter: {msg}")
            };
            let why = if msg.starts_with("unknown frontmatter field") {
                "snipe refuses a field it does not know, because a misspelled one would otherwise be ignored without a word"
            } else {
                "snipe cannot read the frontmatter as written, so it does not guess what the rule's header says"
            };
            return Err(vec![LoadError::at(path, 2, msg, why, "the rule's header is read and the rule loads")]);
        }
    };

    // Identity.
    let id = fm.id.clone().unwrap_or_default();
    if id.is_empty() {
        err(&mut errors, 2, "`id:` is required".into(), "the id is how the rule is named in configs, findings and baselines, and a rule without one cannot be referred to", "the rule loads under its id");
    } else if id.split('/').count() != 2 || id.split('/').any(str::is_empty) {
        err(&mut errors, 2, format!("`id: {id}` must be `<namespace>/<name>`"), "the namespace says which pack the rule belongs to and the name which rule it is, and both are read from the id", "the rule is found by its id");
    } else if let Some(expected) = expected_id
        && expected != id
    {
        err(&mut errors, 2, format!("`id: {id}` must match the file's path, `{expected}`"), "the id and the path would name two different rules, and a config naming one would turn on the other", "the id and the file agree");
    }
    let title = fm.title.clone().unwrap_or_default();
    if title.trim().is_empty() {
        err(&mut errors, 2, "`title:` is required".into(), "the title is the short name shown in lists and the card, and a rule without one is shown by its id alone", "the rule is listed with its title");
    }

    // Languages (L3: a name outside the nine is refused at load).
    let mut languages = Vec::new();
    match &fm.languages {
        None => err(&mut errors, 2, "`languages:` is required".into(), "the languages say which files the rule runs on, and with none it would run on nothing", "the rule runs on the languages you name"),
        Some(names) if names.is_empty() => err(&mut errors, 2, "`languages:` names at least one language".into(), "an empty list means the rule applies to no file", "the rule runs on the languages you name"),
        Some(names) => {
            for n in names {
                match Language::from_name(n) {
                    Some(l) if !languages.contains(&l) => languages.push(l),
                    Some(_) => {}
                    None => {
                        let near = snipe_config::did_you_mean(n, Language::ALL.iter().map(|l| l.name()))
                            .map(|x| format!("; did you mean `{x}`?"))
                            .unwrap_or_default();
                        err(&mut errors, 2, format!("unknown language `{n}`{near}"), "snipe has no grammar for this name, so the rule could not run on files of that language", "the rule runs on the language you meant");
                    }
                }
            }
        }
    }

    let scope = match fm.scope.as_deref() {
        None | Some("file") => Scope::File,
        Some("project") => Scope::Project,
        Some(s) => {
            err(&mut errors, 2, format!("`scope: {s}` must be `file` or `project`"), "`scope` says whether the rule reads one file or the whole project, and only those two exist", "the rule is run once per file or once per project, as you say");
            Scope::File
        }
    };
    let severity = match fm.severity.as_deref() {
        None => Severity::Error,
        Some(s) => Severity::parse(s).unwrap_or_else(|| {
            err(&mut errors, 2, format!("`severity: {s}` must be `error`, `warn` or `info`"), "the severity says how serious the rule's findings are by default, and only those three exist", "the rule's findings carry the severity you give");
            Severity::Error
        }),
    };

    // L4 decisions 1 and 2. A missing or unknown class is one error, not
    // a cascade of checks against a guessed class.
    let fix = match fm.fix.as_deref() {
        None => {
            err(&mut errors, 2, "`fix:` is required: `auto`, `suggest` or `manual` (L4 decision 1)".into(), "every rule has a fix, and the rung says how it is applied (SR-LAW-4)", "the rule loads with its fix named");
            None
        }
        Some(s) => {
            let parsed = FixClass::parse(s);
            if parsed.is_none() {
                err(&mut errors, 2, format!("`fix: {s}` must be `auto`, `suggest` or `manual` (L4 decision 1)"), "the fix is one of three rungs, and snipe will not guess which one was meant", "the rule's fix is applied at the rung you name");
            }
            parsed
        }
    };
    if let Some(class) = fix
        && class != FixClass::Auto
        && fm.fix_reason.as_deref().is_none_or(|r| r.trim().is_empty())
    {
        err(&mut errors, 2, format!("`fix: {class}` needs `fix_reason:`, one line on why it can't be automatic (L4 decision 2)"), "a rule that cannot be applied automatically must say why, so the next reader does not wonder", "the rule loads with its reason on record");
    }
    // SR-RULE-FORMAT decision 2b: a rule that keeps its fix off save says
    // what work in progress the fix would delete.
    if fm.on_edit == Some(false) && fm.fix_reason.as_deref().is_none_or(|r| r.trim().is_empty()) {
        err(&mut errors, 2, "`on_edit: false` needs `fix_reason:`, one line on what work in progress the fix would delete (SR-RULE-FORMAT decision 2b)".into(), "a rule that cannot be applied automatically must say why, so the next reader does not wonder", "the rule loads with its reason on record");
    }
    // SR-RULE-FORMAT decision 2c: one target, on a rule with an edit.
    let fix_target = match &fm.fix_target {
        None => None,
        Some(FixTargetFm { python: Some(p), browsers: None }) => match snipe_config::parse_python_target(p) {
            Some(v) => Some(FixTarget::Python(v)),
            None => {
                err(&mut errors, 2, format!("`fix_target: {{ python: \"{p}\" }}` is not a version; write it as `\"3.9\"` (SR-RULE-FORMAT decision 2c)"), "`fix_target` says from which version the fix is safe, and only a `<major>.<minor>` version can be compared", "the fix is held back for targets below that version");
                None
            }
        },
        Some(FixTargetFm { python: None, browsers: Some(f) }) if !f.trim().is_empty() => Some(FixTarget::Browsers(f.trim().to_owned())),
        Some(_) => {
            err(&mut errors, 2, "`fix_target:` names one target: `{ python: \"3.9\" }` or `{ browsers: <feature id> }` (SR-RULE-FORMAT decision 2c)".into(), "a fix is safe from one version of one thing, and two targets would not say which one decides", "the fix names the one target it depends on");
            None
        }
    };
    if fix_target.is_some() && fix == Some(FixClass::Manual) {
        err(&mut errors, 2, "`fix_target:` says from which version a fix is safe; this rule's fix is `manual` (SR-RULE-FORMAT decision 2c)".into(), "a `manual` fix is not applied by snipe, so there is nothing a target could hold back", "the rule loads with its fix target dropped or its fix raised");
    }
    // SR-RULE-FORMAT decision 2d: a range of Python targets for the finding.
    let finding_target = match &fm.finding_target {
        None => None,
        Some(FindingTargetFm { python: Some(PythonRangeFm { from, below }) }) if from.is_some() || below.is_some() => {
            let mut parse = |key: &str, v: &Option<String>| -> Option<Vec<u64>> {
                let v = v.as_deref()?;
                let parsed = snipe_config::parse_python_target(v);
                if parsed.is_none() {
                    err(&mut errors, 2, format!("`finding_target: {{ python: {{ {key}: \"{v}\" }} }}` is not a version; write it as `\"3.11\"` (SR-RULE-FORMAT decision 2d)"), "`finding_target` limits a finding to a version range, and only a `<major>.<minor>` version can be compared", "the rule reports only for targets in the range");
                }
                parsed
            };
            let (from, below) = (parse("from", from), parse("below", below));
            let ft = FindingTarget { from, below };
            if let (Some(f), Some(_)) = (&ft.from, &ft.below)
                && !ft.admits(f)
            {
                err(&mut errors, 2, "`finding_target:` `from` is not below `below`: no target is in the range (SR-RULE-FORMAT decision 2d)".into(), "a range whose start is not under its end contains no target, so the rule would never report", "the rule reports for the targets in the range");
            }
            Some(ft)
        }
        Some(_) => {
            err(&mut errors, 2, "`finding_target:` is `{ python: { from: \"3.11\", below: \"3.13\" } }`, with `from` or `below` or both (SR-RULE-FORMAT decision 2d)".into(), "a range needs a start, an end or both, and that is the only shape snipe reads", "the rule reports for the targets in the range");
            None
        }
    };
    if let Some(skill) = &fm.fix_skill
        && !KNOWN_SKILLS.contains(&skill.as_str())
    {
        err(&mut errors, 2, format!("`fix_skill: {skill}` ships in no snipe package (L4 decision 10)"), "a skill the package does not ship cannot be offered to the agent, so the fix would point at nothing (SR-LAW-4 decision 10)", "the agent is offered the skill that carries the fix");
    }
    // L4 decision 5: a `manual` rule names its exception. `fix_pending:`
    // stands in for it while W-156 moves the rule up the ladder.
    let fix_exception = match fm.fix_exception.as_deref() {
        None => None,
        Some(s) => {
            let parsed = FixException::parse(s);
            if parsed.is_none() {
                err(&mut errors, 2, format!("`fix_exception: {s}` must be `value`, `restructure`, `authored` or `security` (L4 decision 5)"), "a `manual` rule must be one of four named kinds, so that no rule is manual by habit", "the rule's exception is one of the four");
            }
            parsed
        }
    };
    let fix_pending = fm.fix_pending.filter(|p| !p.trim().is_empty());
    if fix == Some(FixClass::Manual) && fm.fix_exception.is_none() && fix_pending.is_none() {
        err(&mut errors, 2, "a `manual` rule needs `fix_exception:` — `value`, `restructure`, `authored` or `security` (L4 decision 5)".into(), "a `manual` rule is allowed only for four named reasons, and the rule must say which one applies (SR-LAW-4 decision 5)", "the rule loads with its exception named");
    }
    if fix_pending.is_some() && fix != Some(FixClass::Manual) {
        err(&mut errors, 2, "`fix_pending:` marks a `manual` rule waiting to move up the ladder; this rule is not `manual`".into(), "`fix_pending` says a rule is waiting to be raised from `manual`, and a rule that is not `manual` has nothing to wait for", "the rule's fix and its pending note agree");
    }
    if fix_pending.is_some() && fm.fix_exception.is_some() {
        err(&mut errors, 2, "`fix_pending:` and `fix_exception:` exclude each other: a rule waiting to move up has no exception".into(), "an exception says a rule stays `manual` for good, and pending says it will not, so both cannot be true", "the rule says which it is");
    }

    let stability = match fm.stability.as_deref() {
        None | Some("preview") => Stability::Preview,
        Some("stable") => Stability::Stable,
        Some(s) => {
            err(&mut errors, 2, format!("`stability: {s}` must be `stable` or `preview`"), "stability says whether a rule runs by default, and only `stable` and `preview` exist", "the rule is stable or preview, as you say");
            Stability::Preview
        }
    };
    let host = match fm.host.as_deref() {
        None => None,
        Some(h) => match Language::from_name(h) {
            Some(l @ (Language::Html | Language::Markdown)) => Some(l),
            _ => {
                err(&mut errors, 2, format!("`host: {h}` must be a host language: `html` or `markdown`"), "`host` names the language a rule's code sits inside, and only HTML and Markdown host other languages", "the rule reads the code inside that host");
                None
            }
        },
    };
    for (name, spec) in &fm.options {
        if !OPTION_TYPES.contains(&spec.kind.as_str()) {
            err(&mut errors, 2, format!("option `{name}`: unknown type `{}` (one of {})", spec.kind, OPTION_TYPES.join(", ")), "an option's type decides how a config's value is read, and snipe knows only these", "the option is read as the type you pick");
        } else if let Some(d) = &spec.default
            && !spec.accepts(d)
        {
            let why = match crate::calls::parse_call_items(d) {
                Err(e) if spec.kind == "call[]" => format!(": {e}"),
                _ => String::new(),
            };
            err(&mut errors, 2, format!("option `{name}`: the default is not a `{}`{why}", spec.kind), "a default that does not fit the option's own type would fail the first time a config left it out", "the option's default is a value of its type");
        }
    }
    // A `call[]` option declares its `<opt>_mode` (decision 2, W-73).
    let mut fm_options = fm.options.clone();
    for (name, spec) in &fm.options {
        if spec.kind == "call[]" {
            let mode = format!("{name}{}", crate::calls::MODE_SUFFIX);
            if fm.options.contains_key(&mode) {
                err(&mut errors, 2, format!("option `{mode}` is declared by the `call[]` option `{name}`; remove it"), "a `call[]` option already creates this one, so declaring it twice would give it two meanings", "the option is declared once");
            }
            fm_options.insert(
                mode,
                OptionSpec {
                    kind: crate::calls::MODE_KIND.into(),
                    default: Some(serde_json::json!("extend")),
                    description: Some(format!("`extend` adds `{name}` to the rule's default list; `replace` uses it instead")),
                },
            );
        }
    }
    for p in &fm.ported_from {
        if p.split('/').count() < 2 {
            err(&mut errors, 2, format!("`ported_from: {p}` must be `<tool>/<rule>`"), "the source names the tool and rule this one was ported from, and tools that track ports read it in that form", "the port is traced to its source");
        }
    }
    let security = fm.security.as_ref().and_then(|sec| {
        let mut ok = true;
        let severity = match sec.severity.as_deref() {
            None => {
                err(&mut errors, 2, "`security:` needs `severity: high`, `medium` or `low`".into(), "a security rule's severity is how a report ranks it, and a security rule without one cannot be ranked", "the rule is ranked in security reports");
                ok = false;
                None
            }
            Some(v) => SecuritySeverity::parse(v).or_else(|| {
                err(&mut errors, 2, format!("`security:` `severity: {v}` must be `high`, `medium` or `low`"), "a security report ranks by those three levels only", "the rule is ranked in security reports");
                ok = false;
                None
            }),
        };
        if sec.cwe.contains(&0) {
            err(&mut errors, 2, "`security:` `cwe:` lists CWE ids, which start at 1".into(), "a CWE id is a positive number, and `0` or a negative one names no weakness", "the rule is linked to a real weakness");
            ok = false;
        }
        for o in &sec.owasp {
            if !owasp_category(o) {
                err(&mut errors, 2, format!("`security:` `owasp: {o}` must be an OWASP Top 10 category with its edition, `A01:2025` … `A10:2025`"), "an OWASP category is only meaningful with its edition, because the list changes between editions", "the rule is linked to a real category");
                ok = false;
            }
        }
        if sec.cwe.is_empty() && sec.owasp.is_empty() {
            err(&mut errors, 2, "`security:` names at least one `cwe` or `owasp` entry".into(), "a security rule that names neither cannot be traced to a known weakness", "the rule is traced to a weakness");
            ok = false;
        }
        ok.then(|| Security { cwe: sec.cwe.clone(), owasp: sec.owasp.clone(), severity: severity.expect("checked") })
    });
    if let Some((ns, _)) = id.split_once('/')
        && SECURITY_NAMESPACES.contains(&ns)
        && fm.security.is_none()
    {
        err(&mut errors, 2, format!("a `{ns}/` rule carries `security: {{ cwe, owasp, severity }}` (SR-RULE-FORMAT decision 2a)"), "every rule in these namespaces is a security rule, and a security report lists them by their CWE and OWASP ids", "the rule shows up in security reports");
    }
    let invariants = match fm.invariant {
        None => Vec::new(),
        Some(OneOrMany::One(s)) => vec![s],
        Some(OneOrMany::Many(v)) => v,
    };

    // The body, in the template's order (SR-RULE-FORMAT decision 4).
    let pieces = scan(body);
    let mut summary = None;
    let mut why = None;
    let mut block: Option<(usize, Block)> = None;
    let mut block_seen = false;
    let mut h2: Option<String> = None;
    let mut how_to_fix_at = None;
    let mut examples_at = None;
    let mut steps = Vec::new();
    let mut examples: Vec<LanguageExamples> = Vec::new();
    let mut lang: Option<Language> = None;
    let mut kind: Option<ExampleKind> = None;
    let mut choice: Option<String> = None;

    for located in &pieces {
        let line = line_of(body, located.offset, body_line);
        match &located.piece {
            Piece::Heading { level: 2, text } => {
                h2 = Some(text.clone());
                lang = None;
                kind = None;
                match text.as_str() {
                    "How to fix" => {
                        if examples_at.is_some() {
                            err(&mut errors, line, "`## How to fix` comes before `## Examples`".into(), "the examples come last, so that a reader meets the fix before the code", "the rule reads in its fixed order");
                        }
                        how_to_fix_at = Some(line);
                    }
                    "Examples" => examples_at = Some(line),
                    _ => {
                        if examples_at.is_none() {
                            err(&mut errors, line, format!("`## {text}`: other sections go after `## Examples`"), "the loader reads the examples as the last required section, and a section placed before them would be read as part of the wrong one", "the rule's sections are in order");
                        }
                    }
                }
            }
            Piece::Heading { level: 3, text } if h2.as_deref() == Some("Examples") => {
                kind = None;
                lang = Language::from_heading(text);
                match lang {
                    None => err(&mut errors, line, format!("`### {text}` is not a language"), "the examples are grouped by language, and the heading must name one snipe knows", "the examples are read for that language"),
                    Some(l) if examples.iter().any(|e| e.language == l) => {
                        err(&mut errors, line, format!("`### {text}` appears twice"), "one language has one set of examples, and a second set would be read as a repeat", "each language has one set of examples")
                    }
                    Some(l) => examples.push(LanguageExamples { language: l, donts: vec![], dos: vec![], fixed: vec![], choices: vec![] }),
                }
            }
            Piece::Heading { level: 4, text } if h2.as_deref() == Some("Examples") => {
                // `#### Fixed (<label>)`: what one labelled choice gives.
                choice = text.trim().strip_prefix("Fixed (").and_then(|r| r.strip_suffix(')')).map(|l| l.trim().to_owned()).filter(|l| !l.is_empty());
                kind = if choice.is_some() { Some(ExampleKind::Fixed) } else { normalise_kind(text) };
                if kind.is_none() {
                    err(&mut errors, line, format!("`#### {text}` must be `Don't`, `Do`, `Fixed` or `Fixed (<label>)`"), "those four headings are the only ones the loader reads as examples, and anything else would be skipped silently", "the example is read and tested");
                }
            }
            Piece::Fence { info, code } => {
                let (tag, fence_path, fence_options, fence_python) = match fence_info(info) {
                    Ok(t) => t,
                    Err(e) => {
                        err(&mut errors, line, e, "the fence's header names its language and options in a fixed form, and snipe cannot read this one", "the example is read and tested");
                        (String::new(), None, BTreeMap::new(), None)
                    }
                };
                if h2.is_none() && tag == "snipe" {
                    if block_seen {
                        err(&mut errors, line, "a rule has one `snipe` block".into(), "two blocks would give the rule two matchers and two messages, with no way to say which one wins", "the rule has one block");
                    }
                    block_seen = true;
                    match parse_block(code) {
                        Ok(b) => block = Some((line, b)),
                        Err(e) => err(&mut errors, line, e, "the block says what the rule matches and what it says about it, and snipe cannot run a rule it cannot read", "the rule loads and runs"),
                    }
                } else if h2.as_deref() == Some("Examples")
                    && let (Some(l), Some(k)) = (lang, kind)
                {
                    let entry = examples.iter_mut().find(|e| e.language == l).expect("pushed at its heading");
                    let snippet = Snippet { code: code.clone(), path: fence_path, options: fence_options, python: fence_python, line };
                    match k {
                        ExampleKind::Dont => entry.donts.push(snippet),
                        ExampleKind::Do => entry.dos.push(snippet),
                        ExampleKind::Fixed => match &choice {
                            Some(label) => entry.choices.push((label.clone(), snippet)),
                            None => entry.fixed.push(snippet),
                        },
                    }
                }
            }
            Piece::Paragraph { text, starts_strong } if h2.is_none() => {
                if starts_strong.as_deref().is_some_and(|s| s.trim() == "Why:") {
                    if block.is_some() {
                        err(&mut errors, line, "`**Why:**` comes before the snipe block".into(), "the reader should know why the rule exists before they read how it is matched", "the rule reads in its fixed order");
                    }
                    why = Some(text.trim_start_matches("Why:").trim().to_owned());
                } else if summary.is_none() && why.is_none() && block.is_none() {
                    summary = Some(text.clone());
                }
            }
            Piece::OrderedItem { text } if h2.as_deref() == Some("How to fix") => steps.push(text.clone()),
            _ => {}
        }
    }

    if summary.is_none() {
        err(&mut errors, body_line, "a rule opens with one summary paragraph".into(), "the summary is what lists and the card show, and the loader reads it from the first paragraph", "the rule is listed with its summary");
    }
    if why.is_none() {
        err(&mut errors, body_line, "a rule needs a `**Why:**` paragraph".into(), "the why is the argument for the rule, and a rule without one cannot be judged or taught", "the rule is documented with its reason");
    }
    let Some((block_line, block)) = block else {
        if !block_seen {
            errors.push(LoadError::at(
                path,
                body_line,
                "a rule needs a ```snipe block",
                "the block says what the rule matches and what it says about it, so without it there is nothing to run",
                "the rule loads and runs",
            ));
        }
        return Err(errors);
    };
    let _ = block_line;
    if scope == Scope::Project && !matches!(block.kind, BlockKind::Graph(_)) {
        err(&mut errors, 2, "`scope: project` goes with a `graph:` block".into(), "a project rule asks questions of the whole project graph, and the graph block is where it says which", "the rule loads as a project rule");
    }
    if matches!(block.kind, BlockKind::Graph(_)) && scope != Scope::Project {
        err(&mut errors, 2, "a `graph:` block needs `scope: project`".into(), "a graph block reads the whole project, so a rule that holds one cannot run per file", "the rule loads as a project rule");
    }
    // Decision 3f: only TypeScript has types to ask about.
    if matches!(block.kind, BlockKind::Match { types: Some(_), .. })
        && let Some(other) = languages.iter().find(|l| !matches!(l, Language::Typescript | Language::Tsx))
    {
        err(&mut errors, 2, format!("a `type:` rule names only `typescript` and `tsx` in `languages:`, not `{}`", other.name()), "a `type:` rule asks the TypeScript checker, which reads those two languages only", "the rule runs where the checker can read it");
    }
    if block.fix.is_some() && fix == Some(FixClass::Manual) {
        err(&mut errors, block_line, "a `manual` rule has no `fix:` in its snipe block; its fix is `## How to fix`".into(), "a `manual` rule's fix is its written steps, and a `fix:` in the block would claim an edit that is not made", "the rule's fix is its written steps");
    }
    if let Some(class) = fix.filter(|c| *c != FixClass::Manual)
        && block.fix.is_none()
        && !matches!(block.kind, BlockKind::Native(_))
    {
        err(&mut errors, block_line, format!("a `{class}` rule needs a `fix:` in its snipe block (L4)"), "the rung says a fix exists, and without the block's `fix:` there is nothing to apply (SR-LAW-4)", "the rule applies its fix");
    }

    // L4 decision 4: choices are `suggest`, labelled once each, at most
    // one `default`; each labelled `Fixed` block names one of them.
    let labels = block.choice_labels();
    if block.fix.as_ref().is_some_and(|f| f.get("choices").is_some()) {
        if fix != Some(FixClass::Suggest) {
            err(&mut errors, block_line, "a fix with `choices:` is `fix: suggest`: the agent or person picks one (L4 decision 4)".into(), "a choice is made by a person or an agent, so the fix cannot be applied alone (SR-LAW-4 decision 4)", "the rule offers its choices as a suggestion");
        }
        let mut seen = BTreeSet::new();
        for l in &labels {
            if !seen.insert(l) {
                err(&mut errors, block_line, format!("the choice `{l}` is labelled twice"), "a choice is picked by its label, and two with one label cannot be told apart", "each choice has its own label");
            }
        }
    }
    let native_choices = matches!(block.kind, BlockKind::Native(_)) && fix == Some(FixClass::Suggest);
    for e in &examples {
        for (label, s) in &e.choices {
            if !labels.contains(label) && !native_choices {
                err(&mut errors, s.line, format!("`#### Fixed ({label})` names no choice of this rule's fix"), "an example for a choice that does not exist would never be run against a fix", "the example is tested against its choice");
            }
        }
    }
    if matches!(block.kind, BlockKind::Match { auto_when: Some(_), .. }) && fix != Some(FixClass::Auto) {
        err(&mut errors, block_line, "`auto_when:` says where an `auto` rule's findings stay `auto`; this rule is not `auto`".into(), "`auto_when` narrows an automatic fix, so a rule that is not automatic has nothing to narrow", "the rule's fix and its condition agree");
    }

    // L4 decision 3: manual rules carry their steps.
    if fix == Some(FixClass::Manual) && steps.is_empty() {
        let at = how_to_fix_at.unwrap_or(body_line);
        err(&mut errors, at, "a `manual` rule needs `## How to fix` with numbered steps (L4 decision 3)".into(), "a `manual` rule's fix is its steps, so a reader or an agent has nothing to follow without them (SR-LAW-4 decision 3)", "the rule has steps to follow");
    }

    // SR-RULE-FORMAT decision 5: Don't and Do for every declared language.
    if let Some(at) = examples_at {
        for l in &languages {
            match examples.iter().find(|e| e.language == *l) {
                None => err(&mut errors, at, format!("no `### {}` examples for a declared language", l.display()), "a rule is tested on every language it declares, and one with no examples is untested", "the language is tested"),
                Some(e) => {
                    if e.donts.is_empty() {
                        err(&mut errors, at, format!("`### {}` needs a `#### Don't` example", l.display()), "the example that must fire is how the rule's match is proved", "the rule's match is tested");
                    }
                    if e.dos.is_empty() {
                        err(&mut errors, at, format!("`### {}` needs a `#### Do` example", l.display()), "the example that must stay quiet is how the rule's limits are proved", "the rule's limits are tested");
                    }
                }
            }
        }
        for e in &examples {
            if !languages.contains(&e.language) {
                err(&mut errors, at, format!("`### {}` examples for a language the rule does not declare", e.language.display()), "an example for a language the rule is not for would be run against a rule that skips it", "the examples match the rule's languages");
            }
        }
    } else {
        err(&mut errors, body_line, "a rule needs `## Examples`".into(), "examples are how a rule is tested, and an untested rule is not loaded", "the rule is tested");
    }

    if !errors.is_empty() {
        return Err(errors);
    }
    // A pack holds every rule it ships, most of them in no preset, for the
    // life of the process: no list keeps room it will not use (W-172).
    for e in &mut examples {
        e.donts.shrink_to_fit();
        e.dos.shrink_to_fit();
        e.fixed.shrink_to_fit();
        e.choices.shrink_to_fit();
    }
    examples.shrink_to_fit();
    steps.shrink_to_fit();
    Ok(RuleFile {
        path: path.to_owned(),
        id,
        title,
        languages,
        scope,
        file_wide: fm.file_wide,
        files: fm.files,
        exclude: fm.exclude,
        severity,
        fix: fix.expect("checked above"),
        fix_reason: fm.fix_reason,
        on_edit: fm.on_edit.unwrap_or(true),
        fix_target,
        finding_target,
        fix_skill: fm.fix_skill,
        fix_exception,
        fix_pending,
        stability,
        host,
        invariants,
        options: fm_options,
        ported_from: fm.ported_from,
        tags: fm.tags,
        security,
        since: fm.since,
        summary: summary.unwrap_or_default(),
        why: why.unwrap_or_default(),
        block,
        steps,
        examples: examples.into(),
        cases: OnDemand::default(),
        hash: hash_bytes(text.as_bytes()),
    })
}

/// `A01:2025` … `A10:2025`: an OWASP Top 10 category and its edition's year.
fn owasp_category(s: &str) -> bool {
    let Some((cat, year)) = s.split_once(':') else { return false };
    let n = cat.strip_prefix('A').filter(|n| n.len() == 2).and_then(|n| n.parse::<u32>().ok());
    n.is_some_and(|n| (1..=10).contains(&n)) && year.len() == 4 && year.chars().all(|c| c.is_ascii_digit())
}

/// Parse a `<name>.cases.md` sidecar.
pub fn parse_cases(path: &Path, text: &str) -> Result<Vec<Case>, Vec<LoadError>> {
    let mut errors = Vec::new();
    let mut cases: Vec<Case> = Vec::new();
    struct Open {
        title: String,
        line: usize,
        input: Option<(Language, Snippet)>,
        expect: Option<Vec<String>>,
        fixed: Option<String>,
    }
    let mut open: Option<Open> = None;
    let finish = |open: Option<Open>, cases: &mut Vec<Case>, errors: &mut Vec<LoadError>| {
        let Some(o) = open else { return };
        match (o.input, o.expect) {
            (Some((language, input)), Some(expect)) => cases.push(Case { title: o.title, language, input, expect, fixed: o.fixed }),
            (None, _) => errors.push(LoadError::at(
                path,
                o.line,
                format!("case `{}` needs an input fence", o.title),
                "a case runs the rule on a snippet, and without the snippet there is nothing to run it on",
                "the case runs and its result is checked",
            )),
            (_, None) => errors.push(LoadError::at(
                path,
                o.line,
                format!("case `{}` needs an `expect` fence", o.title),
                "a case is checked against what it should report, and without that list it proves nothing",
                "the case runs and its result is checked",
            )),
        }
    };
    for located in scan(text) {
        let line = line_of(text, located.offset, 1);
        match located.piece {
            Piece::Heading { level: 3, text: heading } => {
                finish(open.take(), &mut cases, &mut errors);
                match heading.strip_prefix("case:") {
                    Some(title) => open = Some(Open { title: title.trim().to_owned(), line, input: None, expect: None, fixed: None }),
                    None => errors.push(LoadError::at(
                        path,
                        line,
                        format!("`### {heading}` must be `### case: <title>`"),
                        "a cases file holds only cases, and the heading is how the loader tells one from the next",
                        "the case is read and run",
                    )),
                }
            }
            Piece::Fence { info, code } => {
                let Some(o) = open.as_mut() else { continue };
                let (tag, fence_path, fence_options, fence_python) = match fence_info(&info) {
                    Ok(t) => t,
                    Err(e) => {
                        errors.push(LoadError::at(
                            path,
                            line,
                            format!("case `{}`: {e}", o.title),
                            "the fence's header names its language and options in a fixed form, and snipe cannot read this one",
                            "the case is read and run",
                        ));
                        continue;
                    }
                };
                match tag.as_str() {
                    "expect" => {
                        let lines: Vec<String> = code.lines().map(str::trim).filter(|l| !l.is_empty()).map(str::to_owned).collect();
                        o.expect = Some(if lines == ["(none)"] { Vec::new() } else { lines });
                    }
                    "fixed" => o.fixed = Some(code),
                    _ => match Language::from_fence_tag(&tag) {
                        Some(l) if o.input.is_none() => o.input = Some((l, Snippet { code, path: fence_path, options: fence_options, python: fence_python, line })),
                        Some(_) => errors.push(LoadError::at(
                            path,
                            line,
                            format!("case `{}` has two input fences", o.title),
                            "a case runs the rule on one snippet, and a second would leave it unclear which one the result is for",
                            "the case has one input",
                        )),
                        None => errors.push(LoadError::at(
                            path,
                            line,
                            format!("case `{}`: unknown fence `{tag}`", o.title),
                            "a case reads a snippet in a language snipe knows, plus its `expect` and `fixed` fences, and nothing else",
                            "the case is read and run",
                        )),
                    },
                }
            }
            _ => {}
        }
    }
    finish(open.take(), &mut cases, &mut errors);
    if errors.is_empty() { Ok(cases) } else { Err(errors) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_call_option_declares_its_mode_and_checks_its_items() {
        let spec = OptionSpec { kind: "call[]".into(), default: None, description: None };
        assert!(spec.accepts(&serde_json::json!(["a.b", { "name": "x", "module": ["m"] }])));
        assert!(!spec.accepts(&serde_json::json!([{ "name": "x" }])));
        assert!(!spec.accepts(&serde_json::json!("a.b")));
        let mode = OptionSpec { kind: crate::calls::MODE_KIND.into(), default: None, description: None };
        assert!(mode.accepts(&serde_json::json!("replace")) && !mode.accepts(&serde_json::json!("merge")));
    }

    #[test]
    fn a_finding_target_is_a_half_open_range_of_versions() {
        let t = FindingTarget { from: Some(vec![3, 7]), below: Some(vec![3, 10]) };
        assert!(t.admits(&[3, 7]) && t.admits(&[3, 9, 4]) && !t.admits(&[3, 6]) && !t.admits(&[3, 10]) && !t.admits(&[3, 10, 1]));
        let open = FindingTarget { from: None, below: Some(vec![3, 11]) };
        assert!(open.admits(&[2, 7]) && !open.admits(&[3, 11]));
        assert_eq!(t.label(), "python >= 3.7, < 3.10");
    }

    #[test]
    fn a_fence_takes_a_python_target_and_refuses_a_bad_one() {
        assert_eq!(fence_info("py python=3.10").unwrap().3.as_deref(), Some("3.10"));
        assert!(fence_info("py").unwrap().3.is_none());
        assert!(fence_info("py python=latest").is_err());
    }

    #[test]
    fn a_fence_takes_options_as_compact_json() {
        let (tag, path, options, _) = fence_info("js path=src/a.js options={\"max\":3,\"skip_comments\":false}").unwrap();
        assert_eq!((tag.as_str(), path.as_deref()), ("js", Some("src/a.js")));
        assert_eq!(options.get("max"), Some(&serde_json::json!(3)));
        assert_eq!(options.get("skip_comments"), Some(&serde_json::json!(false)));
        assert!(fence_info("py").unwrap().2.is_empty());
        assert!(fence_info("py options=[1]").is_err());
        assert!(fence_info("py options={\"max\":").is_err());
    }

    const GOOD: &str = r#"---
id: acme/no-var
title: No var
languages: [javascript, typescript]
fix: auto
stability: stable
---

Use `let` or `const` instead of `var`.

**Why:** `var` is function-scoped and hoisted.

```snipe
match:
  kind: variable_declaration
message:
  what: "Use let instead of var"
  why: "`var` is function-scoped and hoisted, so it leaks out of blocks"
  after_fix: "`let` keeps the name inside its block"
fix:
  - replace: "let"
```

## Examples

### JavaScript

#### Don't

```js
var a = 1;
```

#### Do

```js
let a = 1;
```

### TypeScript

#### Don't

```ts
var a: number = 1;
```

#### Do

```ts
let a: number = 1;
```
"#;

    #[test]
    fn a_good_rule_parses() {
        let r = parse_rule(Path::new("acme/no-var.md"), GOOD, Some("acme/no-var")).unwrap();
        assert_eq!(r.languages, vec![Language::Javascript, Language::Typescript]);
        assert_eq!(r.fix, FixClass::Auto);
        assert_eq!(r.summary, "Use let or const instead of var.");
        assert_eq!(r.why, "var is function-scoped and hoisted.");
        assert!(matches!(r.block.kind, BlockKind::Match { .. }));
        assert_eq!(r.examples[1].donts[0].code, "var a: number = 1;\n");
        assert_eq!(r.examples[1].donts[0].line, 44);
    }

    fn errors(text: &str) -> Vec<String> {
        parse_rule(Path::new("acme/no-var.md"), text, Some("acme/no-var")).err().unwrap_or_default().into_iter().map(|e| e.message).collect()
    }

    #[test]
    fn l4_obligations_refuse_at_load() {
        let e = errors(&GOOD.replace("fix: auto\n", ""));
        assert_eq!(e, vec!["`fix:` is required: `auto`, `suggest` or `manual` (L4 decision 1)".to_string()], "one error, not a cascade");
        let e = errors(&GOOD.replace("fix: auto", "fix: suggest"));
        assert!(e.iter().any(|m| m.contains("needs `fix_reason:`")), "{e:?}");
        let e = errors(&GOOD.replace("fix: auto", "fix: manual\nfix_reason: x").replace("fix:\n  - replace: \"let\"\n", ""));
        assert!(e.iter().any(|m| m.contains("needs `## How to fix`")), "{e:?}");
        // L4 decision 5: a `manual` rule names its exception, one of four.
        assert!(e.iter().any(|m| m.contains("needs `fix_exception:`")), "{e:?}");
        let manual = |extra: &str| {
            GOOD.replace("fix: auto", &format!("fix: manual\nfix_reason: x{extra}"))
                .replace("fix:\n  - replace: \"let\"\n", "")
                .replace("## Examples", "## How to fix\n\n1. Do it.\n\n## Examples")
        };
        assert!(errors(&manual("\nfix_exception: authored")).is_empty());
        assert!(errors(&manual("\nfix_pending: choices")).is_empty(), "a rule waiting to move up loads");
        let e = errors(&manual("\nfix_exception: hard"));
        assert!(e.iter().any(|m| m.contains("must be `value`, `restructure`, `authored` or `security`")), "{e:?}");
        let e = errors(&manual("\nfix_exception: value\nfix_pending: choices"));
        assert!(e.iter().any(|m| m.contains("exclude each other")), "{e:?}");
        let e = errors(&GOOD.replace("fix: auto", "fix: auto\nfix_pending: choices"));
        assert!(e.iter().any(|m| m.contains("this rule is not `manual`")), "{e:?}");
        let e = errors(&GOOD.replace("fix: auto", "fix: auto\nfix_skill: snipe-nope"));
        assert!(e.iter().any(|m| m.contains("ships in no snipe package")), "{e:?}");
    }

    #[test]
    fn template_checks() {
        let e = errors(&GOOD.replace("id: acme/no-var", "id: acme/other"));
        assert!(e.iter().any(|m| m.contains("must match the file's path")), "{e:?}");
        let e = errors(&GOOD.replace("languages: [javascript, typescript]", "languages: [javascript, typescript, python]"));
        assert!(e.iter().any(|m| m.contains("no `### Python` examples")), "{e:?}");
        let e = errors(&GOOD.replace("title: No var", "title: No var\ncolour: red"));
        assert!(e.iter().any(|m| m.contains("unknown frontmatter field `colour`")), "{e:?}");
        let e = errors(&GOOD.replace("languages: [javascript, typescript]", "languages: [javascrpt]"));
        assert!(e.iter().any(|m| m.contains("did you mean `javascript`")), "{e:?}");
        let e = errors(&GOOD.replace("message:", "mesage:"));
        assert!(e.iter().any(|m| m.contains("did you mean `message`")), "{e:?}");
        let e = errors(&GOOD.replace("#### Do\n\n```ts", "#### Done\n\n```ts"));
        assert!(e.iter().any(|m| m.contains("must be `Don't`, `Do`, `Fixed` or `Fixed (<label>)`")), "{e:?}");
    }

    #[test]
    fn a_message_is_three_parts_and_a_native_one_two() {
        let full = serde_json::json!({ "what": "w", "why": "y", "after_fix": "a" });
        assert_eq!(parse_message(full.clone(), false), Ok(Message::Parts { what: "w".into(), why: "y".into(), after_fix: "a".into() }));
        assert_eq!(parse_message(full.clone(), false).unwrap().text(), "w — y. Fixing: a.");
        // A plain string never loads (W-201 removed the migration switch).
        assert!(parse_message(serde_json::json!("m"), false).unwrap_err().contains("what`, `why` and `after_fix`"));
        // A native rule: `why` and `after_fix`, never `what`.
        assert!(parse_message(full, true).unwrap_err().contains("takes no `what`"));
        let two = serde_json::json!({ "why": "y", "after_fix": "a" });
        let m = parse_message(two, true).unwrap();
        assert_eq!(m, Message::Native { why: "y".into(), after_fix: "a".into() });
        assert_eq!(m.native("w".into()).0, "w — y. Fixing: a.");
        assert!(parse_message(serde_json::json!({ "why": "y" }), true).unwrap_err().contains("missing `after_fix`"));
        assert!(parse_block("native: x").unwrap_err().contains("needs a `message:` with `why` and `after_fix`"));
        // Each part is required, and non-empty.
        for missing in ["what", "why", "after_fix"] {
            let mut m = serde_json::json!({ "what": "w", "why": "y", "after_fix": "a" });
            m.as_object_mut().unwrap().remove(missing);
            assert_eq!(parse_message(m, false).unwrap_err(), format!("`message:` is missing `{missing}` (L12 needs all three of `what`, `why` and `after_fix`)"));
        }
        let blank = serde_json::json!({ "what": "w", "why": " ", "after_fix": "a" });
        assert!(parse_message(blank, false).unwrap_err().contains("`why` is empty"));
        let typo = serde_json::json!({ "what": "w", "why": "y", "after_fix": "a", "afterfix": "x" });
        assert!(parse_message(typo, false).unwrap_err().contains("unknown key `afterfix`"));
    }

    #[test]
    fn at_names_one_capture_beside_match_only() {
        // SR-RULE-FORMAT decision 3g (W-202).
        let msg = "message:\n  what: w\n  why: y\n  after_fix: a";
        let b = parse_block(&format!("match: {{ pattern: f($X) }}\nat: $X\n{msg}")).unwrap();
        assert!(matches!(b.kind, BlockKind::Match { at: Some(ref a), .. } if a.capture.as_deref() == Some("$X") && a.regex.is_none()));
        assert!(parse_block(&format!("match: {{ pattern: f($$$A) }}\nat: $$$A\n{msg}")).is_ok());
        for bad in ["X", "$x", "$1A", "[$X]"] {
            assert!(parse_block(&format!("match: {{ pattern: f($X) }}\nat: {bad}\n{msg}")).unwrap_err().contains("names one capture"), "{bad}");
        }
        assert!(parse_block(&format!("graph: {{ cycles: true }}\nat: $X\n{msg}")).unwrap_err().contains("only goes with `match:`"));
    }

    #[test]
    fn yaml_is_1_2_so_n_and_on_stay_strings() {
        let r = parse_rule(Path::new("acme/no-var.md"), &GOOD.replace("what: \"Use let instead of var\"", "what: n"), Some("acme/no-var")).unwrap();
        assert_eq!(r.block.message.as_ref().and_then(|m| m.parts()).map(|p| p[0]), Some("n"));
        let e = errors(&GOOD.replace("message:\n  what: \"Use let instead of var\"\n  why: \"`var` is function-scoped and hoisted, so it leaks out of blocks\"\n  after_fix: \"`let` keeps the name inside its block\"", "message: [1]"));
        assert_eq!(e, vec!["`message:` must be a mapping of `what`, `why` and `after_fix`".to_string()], "one error, not a second about a missing block");
    }

    #[test]
    fn a_type_clause_goes_with_match_and_typescript_only() {
        let typed = GOOD.replace("message:\n", "type:\n  $$MATCH: any\nmessage:\n");
        let e = errors(&typed);
        assert!(e.iter().any(|m| m.contains("names only `typescript` and `tsx`")), "{e:?}");
        let ts_only = typed.replace("languages: [javascript, typescript]", "languages: [typescript]");
        let ts_only = ts_only.replace("### JavaScript\n\n#### Don't\n\n```js\nvar a = 1;\n```\n\n#### Do\n\n```js\nlet a = 1;\n```\n\n", "");
        let r = parse_rule(Path::new("acme/no-var.md"), &ts_only, Some("acme/no-var")).unwrap();
        assert!(matches!(&r.block.kind, BlockKind::Match { types: Some(_), .. }));
        let native = "native: x\ntype:\n  $$MATCH: any\nmessage:\n  what: m\n  why: y\n  after_fix: a";
        assert_eq!(parse_block(native).unwrap_err(), "`type:` only goes with `match:`");
    }

    #[test]
    fn a_key_written_twice_is_refused() {
        let e = errors(&GOOD.replace("  kind: variable_declaration\n", "  kind: variable_declaration\n  kind: lexical_declaration\n"));
        assert!(e.iter().any(|m| m.to_lowercase().contains("duplicate")), "{e:?}");
    }

    #[test]
    fn choices_are_suggest_and_their_fixed_blocks_name_one() {
        let choices = "fix:\n  choices:\n    - label: keep let\n      default: true\n      fix: \"let\"\n    - label: keep const\n      fix: \"const\"\n";
        let text = GOOD.replace("fix: auto", "fix: suggest\nfix_reason: let or const is the author's call").replace("fix:\n  - replace: \"let\"\n", choices);
        let r = parse_rule(Path::new("acme/no-var.md"), &text, Some("acme/no-var")).unwrap();
        assert_eq!(r.block.choice_labels(), ["keep let", "keep const"]);
        let e = errors(&text.replace("fix: suggest\n", "fix: auto\n"));
        assert!(e.iter().any(|m| m.contains("a fix with `choices:` is `fix: suggest`")), "{e:?}");
        let labelled = text.replacen("#### Do\n", "#### Fixed (keep const)\n\n```js\nconst a = 1;\n```\n\n#### Do\n", 1);
        let r = parse_rule(Path::new("acme/no-var.md"), &labelled, Some("acme/no-var")).unwrap();
        assert_eq!(r.examples[0].choices.len(), 1);
        assert_eq!(r.examples[0].choices[0].0, "keep const");
        let e = errors(&labelled.replace("Fixed (keep const)", "Fixed (keep var)"));
        assert!(e.iter().any(|m| m.contains("`#### Fixed (keep var)` names no choice")), "{e:?}");
    }

    #[test]
    fn on_edit_defaults_true_and_false_needs_a_reason() {
        let r = parse_rule(Path::new("acme/no-var.md"), GOOD, Some("acme/no-var")).unwrap();
        assert!(r.on_edit);
        let off = GOOD.replace("fix: auto\n", "fix: auto\non_edit: false\n");
        let e = errors(&off);
        assert!(e.iter().any(|m| m.contains("`on_edit: false` needs `fix_reason:`")), "{e:?}");
        let r = parse_rule(Path::new("acme/no-var.md"), &off.replace("on_edit: false\n", "on_edit: false\nfix_reason: a draft keeps it\n"), Some("acme/no-var")).unwrap();
        assert!(!r.on_edit);
    }

    #[test]
    fn auto_when_goes_with_an_auto_match_rule() {
        let text = GOOD.replace("message:", "auto_when:\n  not: { has: { kind: identifier, regex: '^x$' } }\nmessage:");
        assert!(errors(&text).is_empty(), "{:?}", errors(&text));
        let e = errors(&text.replace("fix: auto", "fix: suggest\nfix_reason: x"));
        assert!(e.iter().any(|m| m.contains("`auto_when:` says where")), "{e:?}");
    }

    #[test]
    fn manual_rule_with_steps() {
        let text = GOOD
            .replace("fix: auto", "fix: manual\nfix_reason: needs a human\nfix_exception: authored")
            .replace("fix:\n  - replace: \"let\"\n", "")
            .replace("## Examples", "## How to fix\n\n1. Change `var` to `let`.\n2. Check closures.\n\n## Examples");
        let r = parse_rule(Path::new("acme/no-var.md"), &text, Some("acme/no-var")).unwrap();
        assert_eq!(r.steps, vec!["Change var to let.", "Check closures."]);
    }

    #[test]
    fn security_metadata() {
        let text = GOOD.replace("stability: stable", "stability: stable\nsecurity: { cwe: [79, 1004], owasp: [\"A05:2025\"], severity: high }");
        let r = parse_rule(Path::new("acme/no-var.md"), &text, Some("acme/no-var")).unwrap();
        let s = r.security.unwrap();
        assert_eq!(s.cwe, [79, 1004]);
        assert_eq!(s.severity, SecuritySeverity::High);
        assert_eq!(s.cwe_label(), "(CWE-79, CWE-1004)");
        assert_eq!(s.sarif_tags(), ["security", "external/cwe/cwe-79", "external/cwe/cwe-1004", "external/owasp/A05:2025"]);
        for (tag, hit) in [("cwe:79", true), ("cwe:78", false), ("owasp:A05", true), ("owasp:a05:2025", true), ("owasp:A01", false), ("security", true), ("CWE-1004", true)] {
            assert_eq!(s.matches_tag(tag), hit, "{tag}");
        }
        let e = errors(&GOOD.replace("stability: stable", "stability: stable\nsecurity: { cwe: [79], severity: severe }"));
        assert!(e.iter().any(|m| m.contains("must be `high`, `medium` or `low`")), "{e:?}");
        let e = errors(&GOOD.replace("stability: stable", "stability: stable\nsecurity: { owasp: [A5], severity: low }"));
        assert!(e.iter().any(|m| m.contains("OWASP Top 10 category")), "{e:?}");
        let e = errors(&GOOD.replace("stability: stable", "stability: stable\nsecurity: { severity: low }"));
        assert!(e.iter().any(|m| m.contains("at least one")), "{e:?}");
        let e = errors(&GOOD.replace("stability: stable", "stability: stable\nsecurity: { cwe: [79], severity: low, cvss: 9 }"));
        assert!(!e.is_empty(), "an unknown `security:` key is refused");
        // A rule in a security pack's namespace must carry it.
        let sec = GOOD.replace("id: acme/no-var", "id: sec-js/no-var");
        let e: Vec<String> = parse_rule(Path::new("sec-js/no-var.md"), &sec, Some("sec-js/no-var")).unwrap_err().into_iter().map(|e| e.message).collect();
        assert!(e.iter().any(|m| m.contains("carries `security:")), "{e:?}");
    }

    #[test]
    fn cases_sidecar() {
        let text = "# cases\n\n### case: two vars\n\n```js\nvar a; var b;\n```\n\n```expect\n1:1 acme/no-var\n1:8 acme/no-var\n```\n\n### case: none\n\n```js\nlet a;\n```\n\n```expect\n(none)\n```\n";
        let cases = parse_cases(Path::new("x.cases.md"), text).unwrap();
        assert_eq!(cases.len(), 2);
        assert_eq!(cases[0].expect, vec!["1:1 acme/no-var", "1:8 acme/no-var"]);
        assert!(cases[1].expect.is_empty());
    }
}
