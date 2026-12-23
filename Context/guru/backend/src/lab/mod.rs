#![allow(dead_code)]
//! Indicators lab — user-defined indicator research. Separate from book strategies:
//! nothing here is read by connors.rs, books/* or the admission files.
//! Conventions: series are Vec<f64> aligned to bars; f64::NAN = no value; comparisons with NaN are false;
//! formulas follow TradingView built-in chart indicators (see each definition string).
pub mod api;
pub mod bars;
pub mod bands;
pub mod candles;
pub mod breadth;
pub mod dyn_breadth;
pub mod catalogue;
pub mod fidelity;
pub mod formula;
pub mod foreign;
pub mod json;
pub mod ledger;
pub mod listed;
pub mod markets;
pub mod model;
pub mod ma;
pub mod ma2;
pub mod momentum;
pub mod osc2;
pub mod pairs;
pub mod patterns;
pub mod periods;
pub mod price;
pub mod ratings;
pub mod report;
pub mod resample;
pub mod rules;
pub mod series;
pub mod simulate;
pub mod sources;
pub mod stats;
pub mod stops;
pub mod templates;
pub mod ta;
pub mod trend;
pub mod universe;
pub mod cp;
pub mod ami;
pub mod walkforward;
pub mod scan;
pub mod sectors;
pub mod vol2;
pub mod volatility;
pub mod volume;
pub mod volume2;
pub mod x_ma;
pub mod x_momentum;
pub mod x_momentum2;
pub mod x_trend;
pub mod x_volatility;
pub mod x_volume;
pub mod x_candles;
pub mod x_cycles;
pub mod x_derived;
pub mod x_atlas;
pub mod x_timeless;
pub mod x_census_trend;
pub mod x_census_momentum;
pub mod x_census_candles;
pub mod x_census_stats;
pub mod x_census_misc;
pub mod x_census_patterns;
pub mod x_census_harmonic;
pub mod x_census2_a;
pub mod x_census2_b;
pub mod x_census2_c;
pub mod x_census2_d;
pub mod delta_est;
pub mod x_tvc;
pub mod x_tvd;
pub mod minutes;
pub mod x_intra;
pub mod x_found;
pub mod x_comm_a;
pub mod x_comm_b;
pub mod x_comm_c;
pub mod x_comm_d;
pub mod footprint;
pub mod x_orderflow;
pub mod x_smc;
pub mod x_tv_auto;
pub mod x_tv_misc;
pub mod x_tv_booker;
pub mod x_tv_listed;
pub mod x_gap_f;
pub mod x_gap_g;
pub mod x_gap_c;
pub mod x_gap_e;
pub mod x_gap_b;
pub mod x_gap_a;
pub mod x_gap_d;
#[cfg(test)]
pub mod testdata;
#[cfg(test)]
pub mod parity;
#[cfg(test)]
pub mod pinned;

pub mod futures;
pub mod fo;

#[cfg(test)]
pub mod examples;

pub mod portfolio;
