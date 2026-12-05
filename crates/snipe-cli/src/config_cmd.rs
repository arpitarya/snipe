//! `snipe config --print [--for <file>]` and `snipe config --schema`
//! (SR-CONFIG decisions 6 and 7).

use crate::{fail, load};
use clap::Args;
use snipe_config::TraceEnv;
use snipe_engine::EngineOptions;
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Args)]
pub struct ConfigArgs {
    /// Print every resolved value and where it came from.
    #[arg(long)]
    print: bool,
    /// Print `snipe.schema.json`, the JSON Schema of the config.
    #[arg(long, conflicts_with = "print")]
    schema: bool,
    /// List every scope with its files and where it is written, in the
    /// order they apply.
    #[arg(long, conflicts_with_all = ["print", "schema"])]
    scopes: bool,
    /// Resolve for this file: nested configs, `[scope.<name>]` and `languages` apply.
    #[arg(long = "for", requires = "print")]
    for_path: Option<PathBuf>,
    /// text or json.
    #[arg(long, default_value = "text")]
    format: String,
    /// Show the cache as `--no-cache` would leave it.
    #[arg(long)]
    no_cache: bool,
    /// Resolve with this profile, as `check --profile` would.
    #[arg(long, value_name = "NAME")]
    profile: Option<String>,
}

pub fn run(args: ConfigArgs) -> ExitCode {
    if args.schema {
        print!("{}", snipe_config::SCHEMA);
        return ExitCode::SUCCESS;
    }
    if !args.print && !args.scopes {
        return fail("`snipe config` takes --print [--for <file>], --scopes or --schema");
    }
    let json = match args.format.as_str() {
        "text" => false,
        "json" => true,
        other => return fail(format!("unknown --format `{other}` (text or json)")),
    };
    let options = EngineOptions { no_cache: true, profile: args.profile.clone(), ..EngineOptions::from_env() };
    let pack_env = options.pack_env();
    let project = match load(&args.for_path.iter().cloned().collect::<Vec<_>>(), options) {
        Ok(p) => p,
        Err(e) => return fail(e),
    };
    if args.scopes {
        let scopes = project.config.scope_list();
        if json {
            let v: Vec<serde_json::Value> = scopes
                .iter()
                .map(|s| serde_json::json!({ "name": s.name, "files": s.files, "exclude": s.exclude, "source": s.source, "profile": s.profile }))
                .collect();
            println!("{}", serde_json::to_string_pretty(&v).expect("json"));
        } else if scopes.is_empty() {
            println!("no scopes");
        } else {
            for s in &scopes {
                let exclude = if s.exclude.is_empty() { String::new() } else { format!(" except {}", s.exclude.join(", ")) };
                let profile = s.profile.as_ref().map(|p| format!(" (profile {p})")).unwrap_or_default();
                println!("{}{profile}: {}{exclude}\n    {}", s.name, s.files.join(", "), s.source);
            }
        }
        return ExitCode::SUCCESS;
    }
    let env = TraceEnv { cache_dir: std::env::var("SNIPE_CACHE_DIR").ok(), no_cache: args.no_cache };
    let file = args.for_path.as_deref();
    let mut values = project.config_trace(file, &env);
    // The format `check` and `fix` print without `--format` (SR-CLI-MCP
    // decision 4a): an input of the run, so shown with its source.
    let format_env = snipe_report::FormatEnv::from_env(std::io::IsTerminal::is_terminal(&std::io::stdout()));
    if let Ok((fmt, source)) = snipe_report::resolve_format(None, &format_env) {
        values.push(snipe_config::Traced { key: "format".into(), value: serde_json::json!(fmt.name()), source });
    }
    // Every folder a pack is looked for in, in order, with its source
    // (SR-PACK-LOOKUP decision 8): the lookup itself, not a copy of it.
    let search = snipe_rules::PackSearch::new(&project.config, &pack_env);
    let mut n = std::collections::BTreeMap::new();
    for p in search.places() {
        let i = n.entry(p.registry.name()).or_insert(0usize);
        values.push(snipe_config::Traced {
            key: format!("packs.{}[{i}]", p.registry.name()),
            value: serde_json::json!(snipe_core::normalize_path(&p.dir)),
            source: p.source.into(),
        });
        *i += 1;
    }
    let abs = file.map(|f| std::fs::canonicalize(f).unwrap_or_else(|_| f.to_path_buf()));
    let files = project.config.governing_files(abs.as_deref());
    if json {
        let shown = file.map(snipe_core::normalize_path);
        println!("{}", serde_json::to_string_pretty(&snipe_report::config_json(&values, &files, shown.as_deref())).expect("json"));
    } else {
        print!("{}", snipe_report::config_text(&values, &files));
    }
    ExitCode::SUCCESS
}
