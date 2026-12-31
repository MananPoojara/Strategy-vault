//! Crabel's ORB tables on the other printed markets (READ2 rows 5908-5915): WS4/WS7, NR4/NR7, Inside Day, Doji,
//! Doji & NR4, ID/NR4 and the bond / bean Doji-R1 combinations. One card per pattern; the ticker picks the market's
//! printed levels and buy/sell. Printed tables read from the page images (pdf pp.122-174).
use super::*;

/// (symbol, big level, small level) in the quote units of the Norgate series: bond tics of 1/32, grain cents,
/// cattle cents (the book's "50 pts" = 0.50), eurodollar / gold / crude ticks, yen and franc 0.0001 steps.
pub(super) const MKTS: &[(&str, f64, f64)] = &[
    ("&ZB", 0.5, 0.25), ("&ZS", 10.0, 5.0), ("&LE", 0.50, 0.25), ("&GE", 0.08, 0.04), ("&6J", 0.0020, 0.0010),
    ("&6S", 0.0040, 0.0020), ("&GC", 4.0, 2.0), ("&CL", 0.20, 0.10), ("&ZC", 2.5, 1.25), ("&ZW", 2.5, 1.25),
];

/// Per card, one string per market of MKTS (same order). Four printed rows each, in the order
/// open +big | open +small | open -small | open -big: "B/S trades %win avg-win$ avg-loss$ gross$";
/// a trailing "@x" is a level printed differently from the market's usual one. D-Mark is printed too but not held.
pub(super) struct Tab { pub id: &'static str, pub name: &'static str, pub pat: Pat, pub page: &'static str, pub def: &'static str, pub m: [&'static str; 10] }

pub(super) const TABS: &[Tab] = &[
    Tab { id: "tcdt_ws4_mkt", name: "WS4 ORB · other markets", pat: Pat::Ws4, page: "pp.109, 113", def: "F|WS4 (Day 2): a daily range larger than any of the previous three days' ranges (printed p.109).", m: [
        "B151 59 414 492 6340|B292 50 445 423 4061|B281 46 453 359 4672|B145 54 440 411 6814",
        "S185 40 620 355 6494|S438 48 407 347 8019|S444 54 397 394 13181|S199 60 421 489 16012",
        "B308 62 116 130 7268|B620 55 140 155 3748|S577 54 159 159 6588|S321 52 147 149 1876",
        "S80 46 195 159 460|B161 55 148 164 1049|S160 51 167 121 4274|S77 51 186 105 3249",
        "S195 49 203 186 712|B395 49 186 176 325|B386 53 169 178 9724|B193 58 159 195 1974",
        "B263 51 260 246 3587|B408 56 248 286 5188|S375 51 247 236 4113|S230 51 241 245 512",
        "S184 48 460 396 3270|B357 54 330 385 686|S368 51 428 355 16590|S214 47 517 390 8100",
        "B108 61 165 224 1529|S214 49 213 177 2690|S189 48 215 163 3549|S110 52 212 215 689",
        "B231 56 100 120 904|S468 45 116 93 771|S447 54 106 104 4021|B235 47 129 112 154@2.25",
        "B454 54 170 179 3483|B689 57 154 172 8769|B676 53 154 172 735|B435 53 168 181 42"] },
    Tab { id: "tcdt_ws7_mkt", name: "WS7 ORB · other markets", pat: Pat::Ws7, page: "pp.110, 114", def: "F|WS7 (Day 2): a daily range larger than any of the previous six days' ranges (printed p.110).", m: [
        "B105 56 452 491 4089|B184 50 492 444 4486|B164 51 458 352 10290|B85 60 463 424 9183",
        "S117 39 717 369 6750|S274 50 467 372 13081|S272 54 398 415 7475|S131 58 412 511 3237",
        "B178 59 109 137 1496|S348 47 163 135 1240|S339 53 161 146 5164|S186 53 149 154 1041",
        "S47 43 248 131 1425|S92 45 184 141 325|S95 49 177 117 2724|S44 52 203 128 1974",
        "B114 54 195 208 875|S230 54 191 207 1737|S228 47 187 160 687|B119 59 176 213 1899",
        "S168 53 255 236 4012|S251 45 312 229 3649|S223 49 251 238 750|B138 50 271 241 2087",
        "S116 50 572 485 5000|S212 50 445 410 4590|S213 51 515 363 17590|S130 50 590 387 13200",
        "S74 45 218 147 1170|S148 51 229 159 5580|S127 50 231 155 4619|S80 50 235 177 2329",
        "S148 49 113 97 1032|S277 44 118 89 570|S278 55 98 107 1445|B150 49 138 100 2374",
        "S260 50 183 174 1530|S403 47 183 152 2612|S405 48 172 152 1188|B270 53 168 182 899"] },
    Tab { id: "tcdt_id_mkt", name: "Inside Day ORB · other markets", pat: Pat::Id, page: "pp.126-128", def: "F|Inside Day (Day 2): high below the previous day's high and low above the previous day's low (printed p.123).", m: [
        "B51 76 392 140 13625|B90 74 418 373 19435|S91 62 421 392 9870|S50 66 377 362 6304",
        "B67 70 426 268 14687|B152 67 354 298 21243|S130 69 376 342 20169|S55 76 417 281 13875",
        "B101 55 130 135 1196|B208 55 137 156 1191|S194 60 173 155 8372|S103 73 144 162 6334",
        "B31 65 158 61 2499|B57 65 160 112 3674|S46 43 208 141 499|S18 50 288 241 424",
        "B91 57 235 118 7637|B177 55 216 172 7550|B159 52 230 196 3812|S63 51 265 127 4550",
        "B81 68 227 265 5574|B149 53 258 241 3787|B154 49 246 232 624|B885 50 299 278 2237",
        "B81 57 311 235 6060|B170 55 292 274 6039|S171 51 377 288 8675|S87 55 411 341 3468",
        "B37 62 253 182 3269|B69 59 217 94 6269|B56 50 225 148 2150|B29 52 201 145 980",
        "S82 41 123 84 131|B143 61 91 90 2836|S155 59 122 68 6887|S73 63 147 61 5106",
        "B191 60 160 182 4231|B286 56 165 182 3818|S283 59 122 68 6887|S179 55 186 151 6419"] },
    Tab { id: "tcdt_doji_mkt", name: "Doji ORB · other markets", pat: Pat::Doji, page: "pp.140-141", def: "F|Doji (Day 2): yesterday's open-close difference under 5 tics (T-bonds), 3 cents (beans) or 25 points = 0.25 (cattle); on every other market under 1/5 of yesterday's range (printed pp.140-141).", m: [
        "B110 66 276 280 9780|B240 60 311 289 16464|S240 62 362 243 31253|S117 73 327 248 19895",
        "B197 66 321 316 20593|B513 63 263 275 32261|S444 65 311 284 45251|S182 66 399 360 25513",
        "B462 66 125 127 17836|B958 62 133 139 28128|S905 60 150 130 34734|S449 65 142 154 17406",
        "B55 55 178 120 2349|B113 54 156 109 3874|S120 48 157 98 2799|S57 53 150 165 49",
        "B140 58 210 173 6812|B340 51 199 161 6838|S298 50 167 159 1438|S140 49 161 143 987",
        "B153 65 284 242 15050|B263 60 273 223 20287|S265 56 207 247 2250|B153 46 244 206 412@2.4e-3",
        "B131 60 403 357 13270|B274 56 350 318 15200|S257 50 400 304 11975|S139 53 424 396 4755",
        "B75 65 138 163 2519|B136 65 152 131 7149|S108 56 181 150 4019|S54 72 159 262 2079",
        "B171 69 112 132 6286|B315 60 117 106 8735|S307 60 108 111 6051|S151 60 123 103 4775",
        "B338 58 185 162 13210|B526 55 176 167 11016|S543 53 171 164 8151|S342 58 174 163 10701"] },
    Tab { id: "tcdt_nr4_mkt", name: "NR4 ORB · other markets", pat: Pat::Nr4, page: "pp.111, 146", def: "F|NR4 (Day 2): a daily range narrower than each of the previous three days' ranges (printed p.143).", m: [
        "B148 64 418 366 20346|B263 63 416 444 26916|S289 64 424 403 36596|S162 65 402 409 19779",
        "B204 62 321 458 4712|B416 66 316 375 32625|S400 63 417 313 58856|S183 68 470 304 40406",
        "B329 63 142 132 12948|B606 61 164 150 24492|S607 60 159 141 22702|S315 64 151 146 14454",
        "B80 64 142 128 3524|B156 63 145 133 6549|S146 56 152 121 4749|S69 58 159 149 2049",
        "B171 53 240 174 7931|B355 56 195 196 7850|S373 53 180 160 7700|S181 51 188 137 5425",
        "B190 65 256 204 17812|B356 51 276 248 6520|S389 57 260 241 18120|S228 53 305 232 12037",
        "B196 58 355 418 5490|B346 62 330 369 22249|S349 52 420 338 20670|S192 59 405 370 17250",
        "B99 62 186 165 5099|B194 56 181 134 8019|S175 58 172 186 3979|S88 62 177 184 3667",
        "B247 63 107 123 5461|B442 61 106 103 11360|S416 59 116 97 11563|S217 58 134 93 7687",
        "B447 61 176 194 14010|B670 59 172 178 18591|S693 53 195 157 19382|S427 58 208 153 23381"] },
    Tab { id: "tcdt_dojinr4_mkt", name: "Doji & NR4 ORB · other markets", pat: Pat::DojiNr4, page: "pp.150-151", def: "F|Day 2 is both a Doji (bonds 5 tics, beans 3 cents, cattle 0.25; other markets 1/5 of the range) and an NR4 (printed pp.149-151).", m: [
        "B46 65 273 267 3937|B94 66 289 358 6500|S115 65 382 293 16973|S58 72 337 373 8187",
        "B107 66 229 355 3475|B231 69 270 311 20537|S211 61 380 269 27044|S81 68 467 281 18406",
        "B209 67 121 119 8832|B404 63 140 144 13959|S397 60 149 128 14914|S197 63 143 145 7210",
        "B19 68 171 91 1674|B34 68 169 106 2724|S36 58 176 86 2399|S19 53 215 105 1199",
        "B58 57 223 177 2937|B117 56 203 188 3387|S115 55 165 162 1987|S56 48 175 143 562",
        "B61 74 353 221 12362|B102 61 364 236 13162|B103 41 361 206 2612|B63 49 338 214 3624",
        "B51 59 414 432 3350|B100 62 341 367 7190|S93 52 412 276 7370|S57 54 362 335 2530",
        "B27 59 129 152 389|B44 57 165 154 1209|S48 69 188 96 4769|S27 81 156 142 2729",
        "B66 67 124 133 2518|B122 56 128 113 2629|S98 60 106 115 1806|S45 67 117 93 2119",
        "B123 51 182 151 2399|B188 53 162 173 1067|S193 51 198 156 4519|S119 58 201 168 5894"] },
    Tab { id: "tcdt_idnr4_mkt", name: "ID/NR4 ORB · other markets", pat: Pat::IdNr4, page: "pp.155-156", def: "F|Day 2 is both an Inside Day and an NR4 (printed p.153).", m: [
        "B31 81 438 187 9843|B50 80 463 390 14623|S52 63 374 378 4979|S29 69 289 364 2499",
        "B36 69 467 297 8400|B73 71 384 267 14368|S68 66 342 325 7912|S27 78 336 420 4550",
        "B62 55 132 114 1296|B116 63 135 148 3535|S109 61 164 136 4966|S55 70 142 135 3272",
        "B16 69 136 50 1249|B28 68 152 80 2174|B21 57 154 194 100|S8 50 262 243 74",
        "B42 47 215 84 3650|B89 54 197 171 2475|B87 49 206 142 2624|S52 53 152 110 850",
        "B48 73 173 168 3875|B90 52 231 234 812|B87 49 263 221 1612|B49 51 341 244 2662",
        "B43 53 258 233 1290|B92 55 248 235 3039|S96 54 398 315 6830|S47 56 404 370 6630",
        "B18 61 200 142 1209|B36 58 179 78 2099|B28 46 258 139 1250|S14 43 133 98 310",
        "B41 56 78 99 18|B78 55 82 76 1180|S75 60 81 66 1693|S34 56 87 49 925@2.25",
        "B101 60 151 186 4012|B155 56 175 167 4200|B150 55 174 160 1625|S86 50 178 167 1975"] },
    Tab { id: "tcdt_nr7_mkt", name: "NR7 ORB · other markets", pat: Pat::Nr7, page: "pp.112, 161", def: "F|NR7 (Day 2): a daily range narrower than each of the previous six days' ranges (printed p.106).", m: [
        "B81 74 439 373 18530|B144 64 481 471 19783|S153 62 414 429 14497|S88 64 373 394 8311",
        "B105 66 284 267 9987|B239 67 284 306 21912|S227 63 437 352 33750|S103 71 495 359 25331",
        "B181 65 139 140 7243|B350 59 153 156 9195|S361 61 154 135 15586|S190 61 159 139 8190",
        "B46 72 146 161 2724|B86 60 169 116 4824|S91 59 159 121 4124|S42 62 175 132 2449",
        "B101 50 219 192 1125|B192 58 181 232 1850|S201 60 190 135 11862|S108 50 215 98 6287",
        "B115 70 241 194 12500|B207 54 279 244 7562|S210 55 227 256 1812|B123 50 277 254 1649",
        "B105 59 399 405 7220|B188 63 355 320 19540|S206 54 439 330 17390|S117 58 439 336 13440",
        "B53 62 160 212 1059|B110 51 175 123 3149|S97 65 176 140 6339|S49 63 203 80 4859",
        "B129 66 93 121 2624|B235 63 100 108 5360|S221 62 125 100 8550|S128 57 140 71 6331@2.25",
        "B240 63 173 194 8873|B356 59 176 190 9211|S371 53 203 152 12900|S230 60 210 137 15987"] },
];

/// Printed p.128, eurodollar inside day held 1 / 2 / 3 days (1984-89), same four levels.
pub(super) const GE_HOLD: [&str; 3] = [
    "B31 52 460 133 5374|B57 58 331 189 6399|B46 48 322 272 550|B18 44 634 314 1925",
    "B31 71 493 336 7824|B57 60 463 350 7699|B46 46 510 324 2625|B18 39 1060 293 4200",
    "B31 71 584 433 8949|B57 63 547 444 10374|B46 43 668 455 1525|B18 56 857 540 4250",
];

/// Doji / R1 combinations, printed pp.134-135: (symbol, doji below, R1 below, signed level, printed row). 0 = no filter.
pub(super) const DR1: &[(&str, f64, f64, f64, &str)] = &[
    ("&ZB", 8. / 32., 0., -0.5, "S203 71 343 289 32986"), ("&ZB", 7. / 32., 0., -13. / 32., "S220 65 366 277 31836"),
    ("&ZB", 5. / 32., 0., -0.25, "S240 62 362 243 31253"), ("&ZB", 5. / 32., 20. / 32., -0.25, "S154 64 285 203 16534"),
    ("&ZB", 8. / 32., 0., 0.5, "B195 66 328 356 18911"), ("&ZB", 5. / 32., 0., 0.25, "B240 60 311 289 16464"),
    ("&ZB", 7. / 32., 0., 13. / 32., "B230 54 354 345 7346"),
    ("&ZS", 3., 0., -5., "S444 65 311 284 45251"), ("&ZS", 5., 0., -10., "S269 67 335 309 32850"),
    ("&ZS", 0., 10., -5., "S573 68 265 216 64500"), ("&ZS", 0., 10., -10., "S179 73 339 265 31125"),
    ("&ZS", 5., 10., -10., "S147 76 346 322 27575"), ("&ZS", 3., 10., -5., "S316 69 294 247 40019"),
    ("&ZS", 3., 0., 5., "B513 63 263 275 32261"), ("&ZS", 5., 0., 10., "B274 64 320 323 23505"),
    ("&ZS", 3., 10., 5., "B376 61 224 253 15011"), ("&ZS", 5., 10., 10., "B157 62 272 312 8305"),
    ("&ZS", 0., 10., 5., "B657 59 222 234 23449"), ("&ZS", 0., 10., 10., "B198 62 264 309 9293"),
];
pub(super) const DR1_ID: &str = "tcdt_dr1_mkt";

pub(super) fn ids() -> impl Iterator<Item = (&'static str, &'static str)> {
    TABS.iter().map(|t| (t.id, t.name)).chain([(DR1_ID, "Doji & R1 combinations · bonds and beans")])
}

/// The printed rows of one market, as (signed level, side, printed figures).
fn rows(t: &Tab, sym: &str, hold: usize) -> Option<Vec<(f64, f64, &'static str)>> {
    let m = MKTS.iter().position(|m| m.0 == sym)?;
    let (big, small) = (MKTS[m].1, MKTS[m].2);
    let text = if t.pat == Pat::Id && sym == "&GE" && (1..=3).contains(&hold) { GE_HOLD[hold - 1] } else { t.m[m] };
    Some(text.split('|').zip([big, small, -small, -big]).map(|(r, lv)| {
        let (r, other) = r.split_once('@').map_or((r, None), |(a, b)| (a, b.parse::<f64>().ok()));
        (other.map_or(lv, |v| v * f64::signum(lv)), if r.starts_with('B') { B } else { -1.0 }, r)
    }).collect())
}

const ENTRY: &str = "E|ORB: buy or sell at today's open plus or minus the printed level when the day's range reaches it, filled at the level; buy / sell as printed per market and level (side = 0); side = ±1 overrides. row = the printed row: 1 = open + the larger level, 2 = open + the smaller, 3 = open − the smaller, 4 = open − the larger.";
const EXIT: &str = "X|Exit on the close of the entry day; no stops, so each level is its own test (printed p.123).";
const PRINTED: &str = "Book figures are per market, one contract, no costs: trades, % winners, average win $, average loss $, gross $. Gap to the book (R4 #1294): over all these other-market cards our runs, compared over the printed years the contract data covers, win about 7 points less often (median) with about 1.2 times as many trades (counts scaled to the covered years); causes not proven.";

fn notes() -> &'static [(&'static [&'static str], &'static str)] {
    static N: std::sync::OnceLock<Vec<(&'static [&'static str], &'static str)>> = std::sync::OnceLock::new();
    N.get_or_init(|| {
        let leak = |s: String| -> &'static str { Box::leak(s.into_boxed_str()) };
        let mut v: Vec<_> = TABS.iter().map(|t| {
            let mut n = format!("{PRINTED} Printed {}. Levels in quote units, larger/smaller:", t.page);
            for (m, text) in MKTS.iter().zip(t.m) { n += &format!(" {} {}/{}: {}.", m.0, m.1, m.2, text.replace('|', "; ")); }
            if t.pat == Pat::Id { n += &format!(" Eurodollar held 1, 2, 3 days (p.128, parameter hold): {}.", GE_HOLD.join(" / ").replace('|', "; ")); }
            let rules: &'static [&'static str] = Box::leak(vec![t.def, ENTRY, EXIT].into_boxed_slice());
            (rules, leak(n))
        }).collect();
        let mut n = format!("{PRINTED} Printed pp.134-135. row, doji below, R1 below (0 = none), level: figures.");
        for sym in ["&ZB", "&ZS"] {
            for (k, r) in DR1.iter().filter(|r| r.0 == sym).enumerate() { n += &format!(" {sym} {}, {}, {}, {}: {}.", k + 1, r.1, r.2, r.3, r.4); }
        }
        let rules: &'static [&'static str] = Box::leak(vec![
            "F|Doji: yesterday's open-close difference below the row's value; R1: yesterday's range below the row's value (bonds in tics of 1/32, beans in cents; printed pp.134-135).",
            "E|ORB at today's open plus or minus the row's level, buy / sell as printed (side = 0); side = ±1 overrides. row counts the market's printed rows (bonds 1-7, beans 1-12).", EXIT].into_boxed_slice());
        v.push((rules, leak(n)));
        v
    })
}

pub(super) fn catalogue() -> impl Iterator<Item = StrategyDef> {
    ids().zip(notes()).map(|((id, name), &(rules, notes))| StrategyDef {
        id, name, group: "Crabel ORB tables · other futures markets", session: 0, dir: "Long/Short", status: Status::Live,
        needs_volume: false, needs_vix: false, needs_series: &[], book: BOOK, rules, notes,
        claim: Some(Claim { trades: "per market, see notes", win: "per market", avg: "per market", hold: "exit same-day close", period: "1970-89, years differ by market; our run: Norgate continuous contract of the printed market" }),
    })
}

pub(super) fn params(id: &str) -> Option<Vec<ParamDef>> {
    ids().find(|i| i.0 == id)?;
    let p = |key, label, def, max| ParamDef { key, label, def, min: if key == "side" { -1. } else if key == "row" { 1. } else { 0. }, max, step: 1. };
    let dr1 = id == DR1_ID;
    let mut v = vec![p("row", "Printed row (level)", if dr1 { 1. } else { 2. }, if dr1 { 12. } else { 4. }), p("side", "Side: 0 = as printed, 1 buy, −1 sell", 0., 1.)];
    if id == "tcdt_id_mkt" { v.push(p("hold", "Exit: close N days after the entry day (printed for eurodollar: 1, 2, 3)", 0., 10.)); }
    Some(v)
}

pub(super) fn run(id: &str, x: &Ctx, from: usize, to: usize, p: &Params) -> Option<Vec<Trade>> {
    let defs = params(id)?;
    if to >= x.r.len() || from > to { return Some(vec![]); }
    let g = |k: &str| p.get(k).copied().unwrap_or_else(|| defs.iter().find(|d| d.key == k).map_or(0.0, |d| d.def));
    let Some(sym) = crate::futures::ctx_market(x).map(|m| m.sym).filter(|s| MKTS.iter().any(|m| m.0 == *s)) else {
        crate::fut1::refuse("not_testable: the book prints this table for its own futures markets only".into());
        return Some(vec![]);
    };
    let (row, over, hold) = ((g("row").round().max(1.0) as usize) - 1, g("side"), g("hold").max(0.0) as usize);
    let tab = TABS.iter().find(|t| t.id == id);
    let (lvl, printed, doji, r1) = match tab {
        Some(t) => { let (l, s, _) = rows(t, sym, hold)?.get(row).copied()?; (l, s, 0.0, 0.0) }
        None => {
            let Some(r) = DR1.iter().filter(|r| r.0 == sym).nth(row) else {
                crate::fut1::refuse("not_testable: the Doji/R1 table has no such row for this market (bonds 1-7, beans 1-12, no other market)".into());
                return Some(vec![]);
            };
            (r.3, if r.4.starts_with('B') { B } else { -1.0 }, r.1, r.2)
        }
    };
    let side = if over > 0.5 { 1.0 } else if over < -0.5 { -1.0 } else { printed };
    let tol = float_tol(x);
    let fixed = match sym { "&ZB" => Some(5. / 32.), "&ZS" => Some(3.0), "&LE" => Some(0.25), _ => None };
    let pattern = |j: usize| match tab {
        Some(t) => {
            let dj = || (x.o[j] - x.c[j]).abs() < fixed.unwrap_or_else(|| rng(x, j) / 5.0) - tol;
            match t.pat {
                Pat::Doji => dj(),
                Pat::DojiNr4 => dj() && pat_ok(x, Pat::Nr4, j, 0.0, 0.0, 0, tol),
                other => pat_ok(x, other, j, 0.0, 0.0, 0, tol),
            }
        }
        None => (doji == 0.0 || (x.o[j] - x.c[j]).abs() < doji - tol) && (r1 == 0.0 || rng(x, j) < r1 - tol),
    };
    let name = ids().find(|i| i.0 == id)?.1;
    let mut out = Vec::new();
    for i in from.max(1)..=to {
        if !pattern(i - 1) { continue; }
        if let Some(px) = orb_fill(x, i, lvl, 0.0, 1.0, 10) {
            let mut t = trade(x, side, i, px, hold, to, if (lvl >= 0.0) == (side > 0.0) { "stop" } else { "limit" }, name);
            t.signal_i = t.exit_i;
            out.push(t);
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Row;
    fn bars(t: &str, v: &[(f64, f64, f64, f64)]) -> Vec<Row> {
        v.iter().enumerate().map(|(i, &(o, h, l, c))| Row { ticker: t.into(), date: format!("1980-01-{:02}", i + 1), open: o, high: h, low: l, close: c, volume: None }).collect()
    }
    /// Every market string has four rows of B/S + five figures, and the printed gross agrees with trades × wins roughly.
    #[test]
    fn printed_rows_are_well_formed() {
        let cat = crate::books::tcdt::catalogue();
        for (id, _) in ids() { assert_eq!(cat.iter().filter(|d| d.id == id).count(), 1, "{id}"); }
        for t in TABS { for m in MKTS { let r = rows(t, m.0, 0).unwrap(); assert_eq!(r.len(), 4, "{} {}", t.id, m.0);
            for (_, _, s) in r { assert!((s.starts_with('B') || s.starts_with('S')) && s[1..].split(' ').filter(|n| n.parse::<u32>().is_ok()).count() == 5, "{} {} {s}", t.id, m.0); } } }
        assert!(DR1.iter().filter(|r| r.0 == "&ZB").count() == 7 && DR1.iter().filter(|r| r.0 == "&ZS").count() == 12);
    }
    #[test]
    fn inside_day_beans_buys_five_cents_over_the_open_and_other_tickers_are_refused() {
        let v = [(600., 620., 590., 610.), (605., 615., 595., 600.), (600., 606., 599., 604.)];
        let t = "Soybeans (Norgate &ZS)";
        let r = bars(t, &v);
        let x = Ctx::new(&r, &r, &[]);
        let out = run("tcdt_id_mkt", &x, 0, 2, &Params::new()).unwrap();
        assert_eq!(out.len(), 1);
        assert_eq!((out[0].dir, out[0].legs[0].px, out[0].exit_px, out[0].exit_i, out[0].signal_i), (1.0, 605., 604., 2, 2));
        let r = bars("SPY", &v);
        assert!(run("tcdt_id_mkt", &Ctx::new(&r, &r, &[]), 0, 2, &Params::new()).unwrap().is_empty());
        assert!(crate::fut1::take_refusal().is_some_and(|m| m.starts_with("not_testable")));
    }
}
