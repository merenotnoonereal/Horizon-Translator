//! Legacy 1.8-1.12 `.lang` to `.json` conversion with Latin-1/UTF-8 decoding and key merging.

use std::collections::BTreeMap;
use crate::files::Files;
use crate::mcmeta::{decode_bytes_to_utf8, parse_lenient_json};

pub struct LangStats {
    pub converted: usize,
    pub notes: Vec<String>,
}

pub fn convert_legacy_lang(files: &mut Files) -> LangStats {
    let mut notes = Vec::new();
    let mut converted = 0;

    let mut json_additions = Vec::new();

    for (path, bytes) in &files.entries {
        if let Some(rest) = path.strip_prefix("assets/") {
            if let Some((ns, sub)) = rest.split_once('/') {
                if let Some(filename) = sub.strip_prefix("lang/") {
                    if let Some(code) = filename.strip_suffix(".lang") {
                        let lower_code = code.to_ascii_lowercase();
                        let target_json_path = format!("assets/{ns}/lang/{lower_code}.json");

                        // If the target json already exists, merge into it (existing json keys win,
                        // and non-string values are kept). One that cannot be parsed is left untouched:
                        // overwriting it would drop its translations, and the .lang file stays anyway.
                        let mut merged = serde_json::Map::new();
                        let mut mergeable = true;
                        if let Some(existing_bytes) = files.entries.get(&target_json_path) {
                            let (existing_text, _) = decode_bytes_to_utf8(existing_bytes);
                            match parse_lenient_json(&existing_text) {
                                Ok(Value::Object(map)) => merged = map,
                                _ => {
                                    mergeable = false;
                                    notes.push(format!(
                                        "Kept `{target_json_path}` as-is (not a JSON object); `{path}` was not merged into it."
                                    ));
                                }
                            }
                        }

                        if mergeable {
                            for (k, v) in parse_lang_file(bytes) {
                                merged.entry(k).or_insert(Value::String(v));
                            }
                            if !merged.is_empty() {
                                let entry_count = merged.len();
                                let json_text = serde_json::to_string_pretty(&Value::Object(merged)).unwrap();
                                json_additions.push((target_json_path.clone(), json_text.into_bytes()));
                                converted += 1;
                                notes.push(format!(
                                    "Converted `{path}` -> `{lower_code}.json` ({entry_count} entries)."
                                ));
                            }
                        }
                    }
                }
            }
        }
    }

    for (p, d) in json_additions {
        files.entries.insert(p, d);
    }

    LangStats { converted, notes }
}

use serde_json::Value;

fn parse_lang_file(bytes: &[u8]) -> BTreeMap<String, String> {
    let (text, _) = decode_bytes_to_utf8(bytes);
    let mut map = BTreeMap::new();

    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if let Some((key, val)) = trimmed.split_once('=') {
            map.insert(key.trim().to_string(), val.to_string());
        }
    }

    map
}
