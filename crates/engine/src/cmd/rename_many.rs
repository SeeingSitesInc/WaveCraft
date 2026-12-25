//! The names `track.rename_many` and `clip.rename_many` give: one rule applied to a whole selection.

use serde_json::Value;

use super::{bad, i64_or, str_param};
use crate::Result;

/// The new name of each of `old`, in order. Nothing is renamed when one would come out empty.
pub fn names<'a>(cmd: &str, p: &Value, old: impl ExactSizeIterator<Item = &'a str>) -> Result<Vec<String>> {
    let text = |k: &str| str_param(p, k).unwrap_or_default();
    let (name, find, replace, prefix, suffix) = (text("name").trim(), text("find"), text("replace"), text("prefix"), text("suffix"));
    let asked = p.get("number").and_then(Value::as_i64);
    if name.is_empty() && find.is_empty() && prefix.is_empty() && suffix.is_empty() && asked.is_none() {
        return Err(bad(cmd, "say what to change: `name`, `find`, `prefix`, `suffix` or `number`"));
    }
    // One name for several items needs numbers to tell them apart.
    let first = asked.or((!name.is_empty() && old.len() > 1).then_some(1)).map(|n| n.clamp(0, 999_999));
    let digits = usize::try_from(i64_or(p, "digits", 1).clamp(1, 6)).unwrap_or(1);
    let mut out = Vec::with_capacity(old.len());
    for (i, was) in old.enumerate() {
        let base = if name.is_empty() { was } else { name };
        let base = if find.is_empty() { base.to_string() } else { base.replace(find, replace) };
        let mut new = format!("{prefix}{base}{suffix}");
        if let Some(n) = first {
            let n = n.saturating_add(i64::try_from(i).unwrap_or(i64::MAX));
            new = format!("{} {n:0digits$}", new.trim_end());
        }
        let new = new.trim();
        if new.is_empty() {
            return Err(bad(cmd, format!("`{was}` would be left without a name")));
        }
        out.push(new.to_string());
    }
    Ok(out)
}
