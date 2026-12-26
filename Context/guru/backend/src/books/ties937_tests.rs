//! R4 #931/#932 tie batch 1: a price-unit change (x3) must not change any entry or exit.
//! Prices are whole cents on a short range, so computed levels tie often; open is never mid-range (path order tie).
use crate::connors::{run, Ctx, Params};
use crate::Row;

fn bars(k: i64) -> Vec<Row> {
    let mut s = 0x2545_f491_4f6c_dd1du64;
    let mut rnd = move |n: i64| { s ^= s << 13; s ^= s >> 7; s ^= s << 17; (s % n as u64) as i64 };
    let mut c = 10_000i64;
    (0..3000).map(|i| {
        let prev = c;
        c = (c + rnd(7) - 3 + if c < 9_950 { 1 } else if c > 10_050 { -1 } else { 0 }).max(100);
        let mut o = prev + rnd(3) - 1;
        let (h, l) = (o.max(c) + rnd(4), o.min(c) - rnd(4));
        if h - o == o - l && h > l { o += if o < h { 1 } else { -1 }; }
        let px = |v: i64| (v * k) as f64 / 100.0;
        let (y, m, d) = (1990 + i / 252, 1 + (i % 252) / 21, 1 + i % 21);
        Row { ticker: "SPY".into(), date: format!("{y:04}-{m:02}-{d:02}"), open: px(o), high: px(h), low: px(l), close: px(c), volume: Some((1000 + rnd(5) * 100) as f64) }
    }).collect()
}

#[test]
fn tie_cards_trade_the_same_in_any_price_unit() {
    let (a, b) = (bars(1), bars(3));
    let (xa, xb) = (Ctx::new(&a, &a, &[]), Ctx::new(&b, &b, &[]));
    let (mut bad, mut idle) = (vec![], vec![]);
    for id in include_str!("ties937_ids.txt").split_whitespace() {
        let key = |x: &Ctx| run(id, x, 0, x.r.len() - 1, &Params::new()).map(|t| t.iter().map(|t| (t.legs[0].i, t.exit_i, t.dir > 0.)).collect::<Vec<_>>());
        match (key(&xa), key(&xb)) {
            (Some(p), Some(q)) if p != q => bad.push(id),
            (Some(p), Some(_)) if !p.is_empty() => {}
            _ => idle.push(id),
        }
    }
    println!("no trade on the test series: {idle:?}");
    assert!(bad.is_empty(), "differ x1/x3: {bad:?}");
}
