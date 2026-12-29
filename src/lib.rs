use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};

fn reserved(s: &str) -> bool {
    let upper = s
        .split('.')
        .next()
        .unwrap()
        .trim_end_matches(' ')
        .to_ascii_uppercase();
    matches!(
        upper.as_str(),
        "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
    ) || upper
        .strip_prefix("COM")
        .or_else(|| upper.strip_prefix("LPT"))
        .is_some_and(|n| {
            matches!(
                n,
                "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³"
            )
        })
}

/// Input is the NUL-separated byte stream emitted by Git with -z.
pub fn scan(data: &[u8], limit: Option<usize>) -> Value {
    let paths: BTreeSet<_> = data.split(|&b| b == 0).filter(|p| !p.is_empty()).collect();
    let mut seen = BTreeMap::<String, (&str, bool)>::new();
    let mut checked = BTreeSet::new();
    let mut issues = Vec::new();
    for raw in &paths {
        let Ok(path) = std::str::from_utf8(raw) else {
            issues.push(json!({"rule":"encoding","path":raw.escape_ascii().to_string(),"hint":"Rename using UTF-8"}));
            continue;
        };
        if limit.is_some_and(|n| path.encode_utf16().count() > n) {
            issues.push(json!({"rule":"budget","path":path,"hint":"Shorten the relative path"}));
        }
        let mut end = 0;
        for part in path.split('/') {
            end += part.len();
            let prefix = &path[..end];
            let dir = end < path.len();
            end += 1;
            if !checked.insert((prefix, dir)) {
                continue;
            }
            let mut flag = |rule: &str, hint: &str| {
                issues.push(json!({"rule":rule,"path":prefix,"hint":hint}))
            };
            if reserved(part) {
                flag(
                    "device",
                    "Rename the reserved device name, including its stem",
                )
            }
            if part.ends_with([' ', '.']) {
                flag("suffix", "Remove trailing dots and spaces")
            }
            if part.chars().any(|c| c < ' ' || r#"<>:"\|?*"#.contains(c)) {
                flag("character", "Replace prohibited characters with a dash")
            }
            if part.encode_utf16().count() > 255 {
                flag(
                    "component",
                    "Shorten this name to 255 UTF-16 units or fewer",
                )
            }
            let key = prefix.to_lowercase();
            if let Some(&(other, is_dir)) = seen.get(&key) {
                if other != prefix || dir != is_dir {
                    issues.push(json!({"rule":if dir!=is_dir {"file-directory"}else{"case"},"path":prefix,"other":other,"hint":"Give these entries distinct names even when ignoring case"}));
                }
            } else {
                seen.insert(key, (prefix, dir));
            }
        }
    }
    json!({"paths":paths.len(),"issues":issues})
}
