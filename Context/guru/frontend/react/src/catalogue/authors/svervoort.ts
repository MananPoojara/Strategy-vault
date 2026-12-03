import type {AuthorFile} from '../author-files';

export default {
  order: 2060,
  author: { id: "svervoort", name: "Sylvain Vervoort", tagline: "MetaStock system tests from the LOCKIT package · zero-lag TEMA crossovers", books: [
    { id: "zzpct", sourceIds: [], readerPaths: ["Trading Knowledge I/Stocks & Commodities DVD 11.26 (1982 - 2008) (traders.com)/VOLUMES/V25/C09"], title: "Trading Trendline Breaks (Vervoort, S&C V.25:9; Traders' Tips ZigZag Percent strategy)", year: 2007, blurb: "Vervoort · the percent zigzag as a system: a 5 % move off the running low buys, a 5 % move off the running high sells short, on the close (the Traders' Tips pages print the TradeStation strategy)" }, { id: "svlock", sourceIds: [], readerPaths: ["USB HDD 1/MetaStock/@Systems & Indicators/Sylvain Vervoort's LOCKIT System (traderslibrary.com)/Vervoort.exe"], title: "LOCKIT System for MetaStock: SVE_ST_Cross_ZLCl_ZLHa", year: null, blurb: "Long when the zero-lag 65 TEMA of the typical price crosses above that of the Heikin-Ashi close, out on the cross back; close fills" }] },
  identities: ["Sylvain Vervoort"],
  sourceReview: {
    "zzpct": {"type":"article","people":["Sylvain Vervoort"]},
    "svlock": {"type":"code_package","people":["Sylvain Vervoort"]},
  },
} satisfies AuthorFile;
