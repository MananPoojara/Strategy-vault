//! Exit texts name the parameter in use, not its printed default (label sweep, 3-7 Dec 2026).
use crate::connors::{ParamDef, Params, Trade};

/// For each (printed text, template): `{key}` = the run's value of that parameter (its schema default when not set).
/// A template naming a parameter the id does not have, or rendering to the printed text, changes nothing.
pub fn apply(out: &mut [Trade], p: &Params, schema: Option<Vec<ParamDef>>, map: &[(&str, &str)]) {
    let Some(schema) = schema else { return };
    let mut pairs: Vec<(&str, String)> = Vec::new();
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
        if new != old { pairs.push((old, new)); }
    }
    if pairs.is_empty() { return; }
    // one left-to-right pass: no entry may rewrite text another entry has just produced (REV-1207-K4-lbl: entry and exit channels swapped numbers)
    for t in out.iter_mut() {
        if !pairs.iter().any(|(old, _)| t.reason.contains(old)) { continue; }
        let (mut done, mut rest) = (String::new(), t.reason.as_str());
        while let Some(ch) = rest.chars().next() {
            if let Some((old, new)) = pairs.iter().find(|(old, _)| rest.starts_with(old)) { done.push_str(new); rest = &rest[old.len()..]; }
            else { done.push(ch); rest = &rest[ch.len_utf8()..]; }
        }
        t.reason = done.into();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_produced_number_is_not_rewritten_by_a_later_entry() {
        let def = |key: &'static str, def: f64| ParamDef { key, label: "", def, min: 0., max: 100., step: 1. };
        let mut out = vec![Trade { dir: 1., legs: vec![], exit_i: 0, exit_px: 0., reason: "20-day lowest close; 40-day highest close".into(), entry_kind: "close", signal_i: 0, open: false, exits: vec![] }];
        let p: Params = [("entry".to_string(), 30.), ("exit".to_string(), 40.)].into_iter().collect();
        apply(&mut out, &p, Some(vec![def("entry", 40.), def("exit", 20.)]), &[("20-day lowest close", "{exit}-day lowest close"), ("40-day lowest close", "{entry}-day lowest close"), ("40-day highest close", "{entry}-day highest close")]);
        assert_eq!(out[0].reason, "40-day lowest close; 30-day highest close");
    }
}
