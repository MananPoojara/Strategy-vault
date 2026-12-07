//! Exit texts name the parameter in use, not its printed default (label sweep, 3-7 Dec 2026).
use crate::connors::{ParamDef, Params, Trade};

/// For each (printed text, template): `{key}` = the run's value of that parameter (its schema default when not set).
/// A template naming a parameter the id does not have, or rendering to the printed text, changes nothing.
pub fn apply(out: &mut [Trade], p: &Params, schema: Option<Vec<ParamDef>>, map: &[(&str, &str)]) {
    let Some(schema) = schema else { return };
    'next: for &(old, template) in map {
        let mut new = template.to_string();
        for d in &schema {
            let slot = format!("{{{}}}", d.key);
            if new.contains(&slot) {
                let v = p.get(d.key).copied().unwrap_or(d.def);
                let s = v.to_string();
                // as printed: "3/4", and ".04" without the leading zero inside "SAR(.04,.1)"
                new = new.replace(&slot, &if v == 0.75 && old.contains("3/4") { "3/4".to_string() } else if old.contains("(.") && s.starts_with("0.") { s[1..].to_string() } else { s });
            }
        }
        if new.contains('{') { continue 'next; }
        if new != old { for t in out.iter_mut() { if t.reason.contains(old) { t.reason = t.reason.replace(old, &new); } } }
    }
}
