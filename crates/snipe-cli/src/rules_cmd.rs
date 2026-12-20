//! `snipe rules`, `rules lint`, `rules eject`, `explain`, `new-rule`, and
//! what `snipe test` runs (SR-RULE-AUTHORING decisions 1 and 3,
//! SR-RULE-FORMAT decisions 7 and 8, SR-RULE-PACKS decision 10).

use crate::{fail, load, usage};
use clap::{Args, Subcommand};
use snipe_cache::Key;
use snipe_config::Config;
use snipe_core::template as tpl;
use snipe_core::{FixClass, Language};
use snipe_report::Format;
use snipe_engine::{EngineOptions, Project};
use snipe_rules::{LoadError, LoadedRule, RuleFile, RuleSet, RuleSource, load_pack, load_rules_dir, parse_cases, parse_rule};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;

#[derive(Args)]
pub struct RulesArgs {
    #[command(subcommand)]
    action: Option<RulesAction>,
    /// Only the rules that apply to this file.
    #[arg(long = "for")]
    for_path: Option<PathBuf>,
    /// Why a rule is active, and from which source.
    #[arg(long)]
    why: Option<String>,
    /// Only rules with this tag: `security`, `cwe:<n>`, `owasp:<category>`
    /// (`owasp:A05`) or one of a rule's `tags:`; repeat to need all.
    #[arg(long)]
    tag: Vec<String>,
    /// Each OWASP Top 10:2025 category and the security rules that map to it.
    #[arg(long)]
    security_coverage: bool,
    /// Each pack's rules per fix rung and per `manual` exception (SR-LAW-4
    /// decision 7): the packs the project loads, or with `--packs`, every
    /// pack folder in a directory.
    #[arg(long)]
    fix_stats: bool,
    /// With `--fix-stats`: count every pack folder in this directory.
    #[arg(long, value_name = "DIR", requires = "fix_stats")]
    packs: Option<PathBuf>,
    /// With `--fix-stats`: exit 1 on a problem the ladder's checks find
    /// (SR-LAW-4 decision 5). No count limits a pack's `manual` rules
    /// (decision 6, retired 2026-11-05).
    #[arg(long, requires = "packs")]
    check: bool,
    /// text or json (the shape of the npm `rulesFor` and Python `rules_for`).
    #[arg(long, default_value = "text")]
    format: String,
}

#[derive(Subcommand)]
enum RulesAction {
    /// Check rule files against the template (SR-RULE-FORMAT decision 7).
    Lint { paths: Vec<PathBuf> },
    /// Copy a pack rule into `.snipe/rules/` to customise it.
    Eject { id: String },
}

#[derive(Args)]
pub struct NewRuleArgs {
    /// `<namespace>/<name>`.
    id: String,
    /// The languages it applies to (comma-separated).
    #[arg(long, value_delimiter = ',', required = true)]
    lang: Vec<String>,
    /// `file` or `project`.
    #[arg(long, default_value = "file")]
    scope: String,
    /// `auto`, `suggest` or `manual`.
    #[arg(long, default_value = "auto")]
    fix: String,
}

fn local(rule: RuleFile) -> LoadedRule {
    shared(Arc::new(rule))
}

fn shared(rule: Arc<RuleFile>) -> LoadedRule {
    LoadedRule {
        rule,
        source: RuleSource::Local,
        default: None,
        enabled_by: None,
        shadows: Vec::new(),
        data: Default::default(),
        preview_blocked: false,
        external_allowed: true,
    }
}

fn errors_text(errors: &[LoadError]) -> String {
    errors.iter().map(|e| e.to_string()).collect::<Vec<_>>().join("\n")
}

/// Rules from a pack folder, a rules folder or one rule file.
fn rules_at(path: &Path) -> Result<Vec<LoadedRule>, String> {
    if path.join("snipe-pack.toml").is_file() {
        let pack = load_pack(path).map_err(|e| errors_text(&e))?;
        let source = RuleSource::Pack {
            name: pack.manifest.name.clone(),
            version: pack.manifest.version.clone(),
            first_party: pack.first_party,
            dir: pack.dir.clone(),
        };
        return Ok(pack
            .rules
            .iter()
            .map(|r| LoadedRule { source: source.clone(), data: pack.data.clone(), ..shared(r.clone()) })
            .collect());
    }
    if path.is_dir() {
        return Ok(load_rules_dir(path).map_err(|e| errors_text(&e))?.into_iter().map(local).collect());
    }
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let name = path.file_stem().and_then(|s| s.to_str()).unwrap_or_default();
    let ns = path.parent().and_then(|p| p.file_name()).and_then(|s| s.to_str()).unwrap_or_default();
    let expected = format!("{ns}/{name}");
    let mut rule = parse_rule(path, &text, Some(&expected)).map_err(|e| errors_text(&e))?;
    let cases = path.with_file_name(format!("{name}.cases.md"));
    if let Ok(c) = std::fs::read_to_string(&cases) {
        rule.cases = parse_cases(&cases, &c).map_err(|e| errors_text(&e))?.into();
    }
    Ok(vec![local(rule)])
}

/// Compile rules as the engine would; any error is returned.
fn compile_check(rules: &[LoadedRule]) -> Result<(), String> {
    let mut rs: Vec<LoadedRule> = rules.to_vec();
    rs.sort_by(|a, b| a.rule.id.cmp(&b.rule.id));
    let set = RuleSet { rules: rs, packs: Vec::new(), warnings: Vec::new(), preset_scopes: Vec::new(), engine_settings: Vec::new(), preview_skipped: Vec::new(), fingerprint: Key([0; 32]) };
    Project::from_parts(Config::defaults(PathBuf::from(".")), set, EngineOptions { threads: Some(1), no_cache: true, ..Default::default() })
        .map(|_| ())
        .map_err(|e| e.to_string())
}

/// The rules `snipe test [target]` runs.
pub fn rules_for_test(target: Option<&str>) -> Result<Vec<LoadedRule>, String> {
    match target {
        Some(t) if Path::new(t).exists() => {
            let rules = rules_at(Path::new(t))?;
            compile_check(&rules)?;
            Ok(rules)
        }
        Some(id) => {
            let project = load(&[], EngineOptions::from_env()).map_err(|e| e.to_string())?;
            project.rules.get(id).cloned().map(|r| vec![r]).ok_or_else(|| {
                let near = snipe_config::did_you_mean(id, project.rules.rules.iter().map(|r| r.rule.id.as_str()))
                    .map(|n| format!("; did you mean `{n}`?"))
                    .unwrap_or_default();
                format!("no rule `{id}` in this project{near}")
            })
        }
        None => Ok(load(&[], EngineOptions::from_env()).map_err(|e| e.to_string())?.rules.rules),
    }
}

pub fn rules(args: RulesArgs) -> ExitCode {
    match args.action {
        Some(RulesAction::Lint { paths }) => return lint(paths),
        Some(RulesAction::Eject { id }) => return eject(&id),
        None => {}
    }
    let json = match crate::format(&args.format) {
        Ok(Format::Json) => true,
        Ok(_) => false,
        Err(e) => return fail(e),
    };
    if args.fix_stats {
        return fix_stats(args.packs.as_deref(), args.check, json);
    }
    let mut project = match load(&args.for_path.iter().cloned().collect::<Vec<_>>(), EngineOptions::from_env()) {
        Ok(p) => p,
        Err(e) => return fail(e),
    };
    if let Some(id) = args.why {
        return match project.rule_why(&id, args.for_path.as_deref()) {
            Ok(w) if json => print_json(&snipe_report::why_json(&w)),
            Ok(w) => {
                print!("{}", snipe_report::why_text(&w));
                ExitCode::SUCCESS
            }
            Err(e) => fail(e),
        };
    }
    let mut rows = match &args.for_path {
        Some(p) => match project.rules_for(p) {
            Ok(r) => r,
            Err(e) => return fail(e),
        },
        None => project.list_rules(),
    };
    rows.retain(|r| args.tag.iter().all(|t| r.has_tag(t)));
    if args.security_coverage {
        if json {
            return print_json(&snipe_report::security_coverage_json(&rows));
        }
        print!("{}", snipe_report::security_coverage_text(&rows));
        return ExitCode::SUCCESS;
    }
    if json {
        let v = snipe_report::rules_json(&rows, args.for_path.as_deref().map(snipe_core::normalize_path).as_deref());
        let notes = args.for_path.as_deref().map(|p| project.dependency_notes(p)).unwrap_or_default();
        let mut v = snipe_report::with_dependencies(v, notes);
        // Each pack beside the folder it was loaded from (SR-PACK-LOOKUP decision 8).
        let packs: Vec<serde_json::Value> = project
            .rules
            .packs
            .iter()
            .map(|(label, dir)| {
                let (name, version) = label.rsplit_once('@').unwrap_or((label, ""));
                serde_json::json!({ "name": name, "version": version, "dir": snipe_core::normalize_path(dir) })
            })
            .collect();
        if !packs.is_empty() {
            v["packs"] = serde_json::Value::Array(packs);
        }
        return print_json(&v);
    }
    print!("{}", snipe_report::rules_text(&rows));
    ExitCode::SUCCESS
}

/// `snipe rules --fix-stats [--packs <dir> [--check]]` (SR-LAW-4
/// decisions 5 and 7).
fn fix_stats(packs_dir: Option<&Path>, check: bool, json: bool) -> ExitCode {
    let dirs: Vec<PathBuf> = match packs_dir {
        Some(d) => {
            let mut v: Vec<PathBuf> = match std::fs::read_dir(d) {
                Ok(it) => it.flatten().map(|e| e.path()).filter(|p| p.join("snipe-pack.toml").is_file()).collect(),
                Err(e) => {
                    return fail(usage(
                        format!("{}: {e}", d.display()),
                        "`--packs` points at a folder of packs to count, and it could not be read",
                        "the fix counts are printed for the packs in the folder",
                    ));
                }
            };
            v.sort();
            v
        }
        None => match load(&[], EngineOptions::from_env()) {
            Ok(p) => p.rules.packs.iter().map(|(_, dir)| dir.clone()).collect(),
            Err(e) => return fail(e),
        },
    };
    let mut stats = Vec::new();
    for dir in &dirs {
        let pack = match load_pack(dir) {
            Ok(p) => p,
            Err(e) => {
                return fail(usage(
                    errors_text(&e),
                    "the counts are read from the rules of each pack, and a pack that does not load has none",
                    "the counts are printed for every pack",
                ));
            }
        };
        let name = dir.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| pack.manifest.name.clone());
        stats.push(snipe_rules::FixStats::of(&name, pack.rules.iter().map(|r| &**r)));
    }
    // `--check` holds the ladder's checks; the manual ceiling was one until
    // SR-LAW-4 decision 6 was retired (2026-11-05). Decision 5's
    // `fix_pending:` check joins here with W-156.
    let problems: Vec<String> = Vec::new();
    let _ = check;
    if json {
        print_json(&serde_json::json!({ "packs": stats, "problems": problems }));
    } else {
        print!("{}", snipe_rules::fix_stats_text(&stats));
        for p in &problems {
            eprintln!("error: {p}");
        }
    }
    if problems.is_empty() { ExitCode::SUCCESS } else { ExitCode::from(1) }
}

fn print_json(v: &serde_json::Value) -> ExitCode {
    println!("{}", serde_json::to_string_pretty(v).expect("json"));
    ExitCode::SUCCESS
}

fn lint(paths: Vec<PathBuf>) -> ExitCode {
    // The config only: loading the rule set would refuse the very rules
    // lint is asked about.
    let paths = if paths.is_empty() {
        match snipe_config::find_config(Path::new(".")) {
            Ok(c) => vec![c.rules_dir()],
            Err(e) => return fail(e),
        }
    } else {
        paths
    };
    let mut problems = 0;
    let mut checked = 0;
    for p in &paths {
        match rules_at(p).and_then(|rules| {
            checked += rules.len();
            compile_check(&rules)
        }) {
            Ok(()) => {}
            Err(e) => {
                problems += e.lines().count();
                println!("{e}");
            }
        }
    }
    println!("{checked} rule files · {problems} problems");
    if problems == 0 { ExitCode::SUCCESS } else { ExitCode::from(1) }
}

fn eject(id: &str) -> ExitCode {
    let project = match load(&[], EngineOptions::from_env()) {
        Ok(p) => p,
        Err(e) => return fail(e),
    };
    let Some(r) = project.rules.get(id) else {
        return fail(usage(
            format!("no rule `{id}` in this project"),
            "`eject` copies a rule from a pack into your rules folder, and none of the packs this project extends has this id",
            "the rule is copied and your copy shadows the pack's",
        ));
    };
    if r.source == RuleSource::Local {
        return fail(usage(
            format!("`{id}` is already a local rule ({})", snipe_core::normalize_path(&r.rule.path)),
            "`eject` copies a pack's rule into your rules folder, and this one is already there",
            "the local rule stays as it is; edit it in place",
        ));
    }
    let (ns, name) = id.split_once('/').expect("ids are namespace/name");
    let dest = project.config.rules_dir().join(ns).join(format!("{name}.md"));
    if dest.exists() {
        return fail(usage(
            format!("{} exists", snipe_core::normalize_path(&dest)),
            "copying the rule there would overwrite a file that is already in your rules folder",
            "the rule is copied once the existing file is moved or removed",
        ));
    }
    let copy = |from: &Path, to: &Path| -> std::io::Result<()> {
        std::fs::create_dir_all(to.parent().expect("a folder"))?;
        std::fs::copy(from, to).map(|_| ())
    };
    if let Err(e) = copy(&r.rule.path, &dest) {
        return fail(usage(
            format!("{}: {e}", snipe_core::normalize_path(&dest)),
            "the rule file could not be copied into your rules folder",
            "the rule is copied and your copy shadows the pack's",
        ));
    }
    let cases = r.rule.path.with_file_name(format!("{name}.cases.md"));
    if cases.is_file() {
        let _ = copy(&cases, &dest.with_file_name(format!("{name}.cases.md")));
    }
    println!("ejected {id} from {} to {}; the local copy now shadows it", r.source.label(), snipe_core::normalize_path(&dest));
    ExitCode::SUCCESS
}

pub fn explain(id: &str, format: &str) -> ExitCode {
    let json = match crate::format(format) {
        Ok(Format::Json) => true,
        Ok(_) => false,
        Err(e) => return fail(e),
    };
    if let Some(e) = snipe_rules::engine_rule(id) {
        if json {
            return print_json(&snipe_report::explain_engine_json(e));
        }
        print!("{}", snipe_report::explain_engine_text(e));
        return ExitCode::SUCCESS;
    }
    let project = match load(&[], EngineOptions::from_env()) {
        Ok(p) => p,
        Err(e) => return fail(e),
    };
    match project.find_rule(id) {
        Ok(r) if json => print_json(&snipe_report::explain_json(r)),
        Ok(r) => {
            print!("{}", snipe_report::explain_text(r));
            ExitCode::SUCCESS
        }
        Err(e) => fail(e),
    }
}

/// The rule template with every required field filled
/// (SR-RULE-FORMAT decision 8).
pub fn template(id: &str, languages: &[Language], scope: &str, fix: FixClass) -> String {
    // The scaffold's text is templates/new-rule/ (SR-LAW-10); this only picks
    // which optional parts go in.
    let project = scope == "project";
    let part = |path: &str, on: bool| if on { tpl::text(path) } else { "" };
    let names: Vec<&str> = languages.iter().map(|l| l.name()).collect();
    let examples: String = languages
        .iter()
        .map(|l| tpl::render("new-rule/example.md", &[("language", l.display()), ("ext", l.extension())]).expect("example template"))
        .collect();
    tpl::render(
        "new-rule/rule.md",
        &[
            ("id", id),
            ("languages", &names.join(", ")),
            ("scope", part("new-rule/scope-project.md", project)),
            ("fix", &fix.to_string()),
            ("fix_reason", part("new-rule/fix-reason.md", fix != FixClass::Auto)),
            ("fix_exception", part("new-rule/fix-exception.md", fix == FixClass::Manual)),
            ("since", snipe_core::VERSION),
            ("matcher", tpl::text(if project { "new-rule/matcher-project.md" } else { "new-rule/matcher-file.md" })),
            ("fix_line", part("new-rule/fix-line.md", fix != FixClass::Manual)),
            ("how_to_fix", part("new-rule/how-to-fix.md", fix == FixClass::Manual)),
            ("examples", &examples),
        ],
    )
    .expect("new-rule template")
}

/// A namespace or name that is one plain path segment: letters, digits,
/// `-`, `_` and `.`, not starting with `.`, so the file lands inside the
/// rules folder (`../x` and `a\b` are refused).
fn plain_segment(s: &str) -> bool {
    !s.is_empty() && !s.starts_with('.') && s.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
}

pub fn new_rule(args: NewRuleArgs) -> ExitCode {
    let Some((ns, name)) = args.id.split_once('/').filter(|(a, b)| plain_segment(a) && plain_segment(b)) else {
        return fail(usage(
            "a rule id is `<namespace>/<name>`, each letters, digits, `-`, `_` or `.`",
            "the id becomes a folder and a file name in your rules folder, so it cannot hold a path separator or start with a dot",
            "the rule is written at `<namespace>/<name>.md`",
        ));
    };
    let mut languages = Vec::new();
    for l in &args.lang {
        match Language::from_name(l) {
            Some(x) => languages.push(x),
            None => {
                return fail(usage(
                    format!("unknown language `{l}`"),
                    "a rule is written for languages snipe supports, and it has no grammar for this name",
                    "the rule is written for the languages you name",
                ));
            }
        }
    }
    let Some(fix) = FixClass::parse(&args.fix) else {
        return fail(usage(
            "--fix is `auto`, `suggest` or `manual`",
            "the rule's fix is one of three rungs, and snipe will not guess which you mean (SR-LAW-4)",
            "the rule is written with the fix rung you pick",
        ));
    };
    if args.scope != "file" && args.scope != "project" {
        return fail(usage(
            "--scope is `file` or `project`",
            "a rule reads one file or the whole project, and only those two exist",
            "the rule is written for the scope you pick",
        ));
    }
    let project = match load(&[], EngineOptions::from_env()) {
        Ok(p) => p,
        Err(e) => return fail(e),
    };
    let dest = project.config.rules_dir().join(ns).join(format!("{name}.md"));
    if dest.exists() {
        return fail(usage(
            format!("{} exists", snipe_core::normalize_path(&dest)),
            "writing the new rule there would overwrite a rule that is already in your rules folder",
            "the new rule is written once the existing file is moved or removed",
        ));
    }
    let text = template(&args.id, &languages, &args.scope, fix);
    if let Err(e) = std::fs::create_dir_all(dest.parent().expect("a folder")).and_then(|_| std::fs::write(&dest, text)) {
        return fail(usage(
            format!("{}: {e}", snipe_core::normalize_path(&dest)),
            "the rule file could not be written into your rules folder",
            "the rule is written and `snipe test` can run it",
        ));
    }
    println!("wrote {}; next: write a failing Don't, then `snipe tree` and `snipe test {}`", snipe_core::normalize_path(&dest), args.id);
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rule_ids_stay_inside_the_rules_folder() {
        for bad in ["..", "../x", "x/..", ".hidden", "a\\b", "a b", ""] {
            assert!(!plain_segment(bad), "{bad}");
        }
        for good in ["acme", "no-foo", "v2_rule", "a.b"] {
            assert!(plain_segment(good), "{good}");
        }
    }

    #[test]
    fn a_fresh_scaffold_passes_rules_lint() {
        for fix in [FixClass::Auto, FixClass::Suggest, FixClass::Manual] {
            let text = template("acme/new", &[Language::Typescript, Language::Python, Language::Css, Language::Toml], "file", fix);
            let rule = parse_rule(Path::new("acme/new.md"), &text, Some("acme/new")).unwrap_or_else(|e| panic!("{fix}: {}", errors_text(&e)));
            compile_check(&[local(rule)]).unwrap_or_else(|e| panic!("{fix}: {e}"));
        }
    }
}
