//! snipe's confusables table, the data package `@snipelint/data-confusables` /
//! `snipelint-data-confusables` (L6 decision 15; L11 D-54; W-182): the non-ASCII
//! characters Unicode's `confusables.txt` lists as easy to mistake for one
//! ASCII character, with that character and the two names. Optional: without
//! it `py/ambiguous-unicode-character-{string,docstring,comment}` report
//! nothing.
//!
//! Found where packs are found (SR-PACK-LOOKUP): `node_modules/@snipelint/
//! data-confusables/`, or `<site-packages>/snipelint_data_confusables/`, holding
//! `data/confusables.json`; in a checkout of this repository also
//! `data-packages/confusables/` (under the project root, or `EngineOptions::
//! data_packages`, which the rule tester sets). Read from disk only (L5), once per run, and
//! only when a rule asks for it (`FileContext::data_table`): a run that does
//! not turn the rule on never opens the file.

use crate::Project;
use snipe_config::Registry;
use snipe_rules::PackSearch;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// The table's file inside the package.
pub const TABLE_FILE: &str = "data/confusables.json";
/// The npm package and the PyPI distribution.
pub const NPM_NAME: &str = "@snipelint/data-confusables";
pub const PYPI_NAME: &str = "snipelint-data-confusables";
/// The table schemas this engine reads.
pub const SCHEMAS: &[u64] = &[1];

/// The table as loaded.
#[derive(Clone, Debug)]
pub struct ConfusablesTable {
    /// The data's own version, `YYYY.M.D` (L6 decision 15).
    pub version: String,
    /// The folder it was loaded from.
    pub dir: PathBuf,
    /// The whole file, parsed once and shared with the rules that read it.
    pub value: Arc<serde_json::Value>,
}

impl ConfusablesTable {
    /// Parse `data/confusables.json`; `Err` says what is wrong.
    pub fn parse(text: &str, dir: &Path) -> Result<ConfusablesTable, String> {
        let v: serde_json::Value = serde_json::from_str(text).map_err(|e| format!("not JSON: {e}"))?;
        let schema = v.get("schema").and_then(|s| s.as_u64()).ok_or("no `schema`")?;
        if !SCHEMAS.contains(&schema) {
            return Err(format!("schema {schema} is newer than this snipe reads; upgrade snipe"));
        }
        let version = v.get("version").and_then(|s| s.as_str()).ok_or("no `version`")?.to_owned();
        let len = v.get("from").and_then(|a| a.as_array()).map(Vec::len).ok_or("no `from`")?;
        for key in ["to", "names"] {
            if v.get(key).and_then(|a| a.as_array()).map(Vec::len) != Some(len) {
                return Err(format!("`{key}` is not parallel to `from`"));
            }
        }
        if v.get("target_names").and_then(|t| t.as_object()).is_none() {
            return Err("no `target_names`".to_owned());
        }
        Ok(ConfusablesTable { version, dir: dir.to_owned(), value: Arc::new(v) })
    }
}

/// The package's folder: by the search packs use, in its order, then the
/// repository's own `data-packages/confusables/`.
pub fn find(search: &PackSearch, root: &Path, extra: Option<&Path>) -> Option<PathBuf> {
    let installed = search.order.iter().find_map(|r| {
        let (places, folder) = match r {
            Registry::Npm => (&search.npm, NPM_NAME.to_owned()),
            Registry::Pypi => (&search.pypi, PYPI_NAME.replace('-', "_")),
        };
        places.iter().map(|p| p.dir.join(&folder)).find(|d| d.join(TABLE_FILE).is_file())
    });
    installed.or_else(|| [root.join("data-packages/confusables"), extra.map(|e| e.join("confusables")).unwrap_or_default()].into_iter().find(|d| d.join(TABLE_FILE).is_file()))
}

impl Project {
    /// The confusables table, when its package is installed; a table that
    /// cannot be read is a warning and no table.
    pub fn confusables_table(&self) -> Option<&ConfusablesTable> {
        self.confusables
            .get_or_init(|| {
                let dir = find(&crate::pack_search(&self.config, &self.options), self.root(), self.options.data_packages.as_deref())?;
                let text = std::fs::read_to_string(dir.join(TABLE_FILE)).ok()?;
                match ConfusablesTable::parse(&text, &dir) {
                    Ok(t) => Some(t),
                    Err(why) => {
                        eprintln!("snipe: warning: {} is not read: {why}", snipe_core::normalize_path(&dir.join(TABLE_FILE)));
                        None
                    }
                }
            })
            .as_ref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_table_parses_and_refuses_what_it_cannot_read() {
        let ok = r#"{"schema":1,"version":"2026.11.8","from":[1072],"to":["a"],"names":["CYRILLIC SMALL LETTER A"],"target_names":{"a":"LATIN SMALL LETTER A"}}"#;
        assert_eq!(ConfusablesTable::parse(ok, Path::new(".")).unwrap().version, "2026.11.8");
        assert!(ConfusablesTable::parse(r#"{"schema":9,"version":"x"}"#, Path::new(".")).unwrap_err().contains("newer"));
        assert!(ConfusablesTable::parse(r#"{"schema":1,"version":"x"}"#, Path::new(".")).unwrap_err().contains("from"));
    }
}
