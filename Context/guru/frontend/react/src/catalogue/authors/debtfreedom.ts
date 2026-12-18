import type {AuthorFile} from '../author-files';

export default {
  order: 2909,
  author: { id: "debtfreedom", name: "DebtFreedomFx.com Team", tagline: "Secrets of Forex DebtFreedom \u00b7 RSI14 + RSI3 and a WMA 5 / 20 crossover", books: [
    { id: "dfxsec", sourceIds: [], readerPaths: ["Trading Knowledge I/Secrets of Forex 1.1 Course (debtfreedomfx.com)/Forex master.pdf"], title: "Secrets of Forex DebtFreedom, Version 1.1", year: 2007, blurb: "DebtFreedomFx.com Team · two coded rules: RSI14 with RSI3 together overbought / oversold (ch.4) and the WMA 5 / 20 crossover stop and reverse (ch.6, run on the currency futures); the stochastic and parabolic SAR chapters give no objective trigger" }] },
  identities: ["DebtFreedomFx.com Team"],
  profile: {
    "kind": "collection",
    "mastery": [
      "Foreign exchange",
      "Technical indicators"
    ],
    "summary": "DebtFreedomFx.com sold a Malaysian forex e-book course. This profile rests on that course e-book only.",
    "known_for": [
      "Secret of DebtFreedom Forex"
    ],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "dfxsec": {"type":"book","people":["DebtFreedomFx.com Team"]},
  },
} satisfies AuthorFile;
