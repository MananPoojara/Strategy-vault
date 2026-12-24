import type {AuthorFile} from '../author-files';

export default {
  order: 3354,
  author: { id: "rhoads", name: "Russell Rhoads", tagline: "Trading VIX Derivatives · the VIX as a stock market indicator · buy a 1% drop when the VIX is up", books: [
    { id: "rhvix", sourceIds: [], readerPaths: ["D080915 Rhoads, Trading VIX Derivatives (Wiley, 2011)"], title: "Trading VIX Derivatives", year: 2011, blurb: "Rhoads · Ch. 9: buy the S&P 500 after a day down 1% when the VIX is up 3%, hold one day (Table 9.4); long while the index is above its moving average and the VIX below its own (Table 9.3); the GLD / VIX ratio, buy above 2.75, sell below 6.25, hold 15 days (Table 9.9, from 2005); runs on SPX (default) and on SPY (the ETF); the first two also, as a declared adaptation, on NIFTY 50 with India VIX (GLD / VIX does not: GLD is a US price). The book's VIX futures spreads and put-call ratio are not run (no VIX futures by expiry or VIX option volume in the vault)" }] },
  identities: ["Russell Rhoads"],
  profile: {
    "kind": "collection",
    "mastery": ["VIX futures and options"],
    "summary": "Russell Rhoads wrote Trading VIX Derivatives (Wiley, 2011) on trading and hedging with VIX futures, options and exchange traded notes. This profile rests on that book only.",
    "known_for": ["Trading VIX Derivatives"],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "rhvix": {"type":"book","people":["Russell Rhoads"]},
  },
} satisfies AuthorFile;
