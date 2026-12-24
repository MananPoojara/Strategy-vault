//! Indicator lines a strategy decided on, for the backtest page (user 24 Dec 2026). A book hands over the arrays its rule has
//! already calculated; nothing here is calculated again or read back by a rule. Off unless `detail` opened a scope, so every
//! other run (lists, sweeps, baskets) pays one thread-local check.
use std::cell::RefCell;
use std::fmt::Write;

struct Line { pane: &'static str, label: String, values: Vec<f64> }
struct Level { pane: &'static str, label: &'static str, value: f64, side: i8 }
#[derive(Default)]
struct Plots { lines: Vec<Line>, levels: Vec<Level>, lag: usize, none: bool }
thread_local! { static OPEN: RefCell<Option<Plots>> = const { RefCell::new(None) }; }

/// Pane name of lines drawn over the candles.
pub const PRICE: &str = "price";

pub struct Scope;
pub fn scope() -> Scope { OPEN.with(|p| *p.borrow_mut() = Some(Plots::default())); Scope }
impl Drop for Scope { fn drop(&mut self) { OPEN.with(|p| *p.borrow_mut() = None); } }

pub fn on() -> bool { OPEN.with(|p| p.borrow().is_some()) }
fn with(f: impl FnOnce(&mut Plots)) { OPEN.with(|p| if let Some(p) = p.borrow_mut().as_mut() { f(p) }) }
/// One line, one value per bar of the context (NaN = not available yet). The same pane and label again replaces the line.
pub fn line(pane: &'static str, label: impl FnOnce() -> String, values: &[f64]) {
    with(|p| { let label = label(); p.lines.retain(|l| l.pane != pane || l.label != label); p.lines.push(Line { pane, label, values: values.to_vec() }); });
}
/// A fixed level of the rule in that pane. `side`: 1 buy, -1 sell short, 0 both or exit only.
pub fn level(pane: &'static str, label: &'static str, value: f64, side: i8) {
    with(|p| { p.levels.retain(|l| l.pane != pane || l.label != label); p.levels.push(Level { pane, label, value, side }); });
}
/// Bars between the values that decided an entry and its fill: 0 = same bar, 1 = decided on the close, filled on the next bar.
pub fn lag(bars: usize) { with(|p| p.lag = bars); }

/// The rule reads prices, dates or patterns only: the page says so instead of drawing a line.
pub fn none() { with(|p| p.none = true); }

/// `,"plots":{...}` for bars from..=to, or nothing when the strategy hands over no lines.
pub fn json(from: usize, to: usize, num: fn(f64) -> String) -> String {
    OPEN.with(|p| {
        let p = p.borrow();
        let Some(p) = p.as_ref().filter(|p| p.none || !p.lines.is_empty()) else { return String::new() };
        let mut o = format!(",\"plots\":{{\"entry_lag\":{},\"lines\":[", p.lag);
        for (k, l) in p.lines.iter().enumerate() {
            let v: Vec<String> = (from..=to).map(|i| l.values.get(i).map_or("null".into(), |v| num(*v))).collect();
            let _ = write!(o, "{}{{\"pane\":\"{}\",\"label\":\"{}\",\"values\":[{}]}}", if k > 0 { "," } else { "" }, crate::esc(l.pane), crate::esc(&l.label), v.join(","));
        }
        o.push_str("],\"levels\":[");
        for (k, l) in p.levels.iter().enumerate() {
            let _ = write!(o, "{}{{\"pane\":\"{}\",\"label\":\"{}\",\"value\":{},\"side\":{}}}", if k > 0 { "," } else { "" }, crate::esc(l.pane), l.label, num(l.value), l.side);
        }
        o.push_str("]}");
        o
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn records_only_inside_a_scope_and_never_leaks() {
        line(PRICE, || panic!("label built while off"), &[1.]);
        { let _s = scope(); line(PRICE, || "A".into(), &[1., f64::NAN, 3.]); line(PRICE, || "A".into(), &[1., f64::NAN, 4.]); level("RSI", "Buy above", 51., 1); lag(1);
          assert_eq!(json(1, 2, crate::num), ",\"plots\":{\"entry_lag\":1,\"lines\":[{\"pane\":\"price\",\"label\":\"A\",\"values\":[null,4]}],\"levels\":[{\"pane\":\"RSI\",\"label\":\"Buy above\",\"value\":51,\"side\":1}]}"); }
        assert!(!on() && json(0, 0, crate::num).is_empty());
    }
}
