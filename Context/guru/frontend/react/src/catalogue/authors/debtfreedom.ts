import type {AuthorFile} from '../author-files';

export default {
  order: 2909,
  author: { id: "debtfreedom", name: "DebtFreedomFx.com Team", tagline: "Secret of DebtFreedom Forex \u00b7 a weighted moving average crossover for currencies", books: [
    { id: "dfwma", sourceIds: [], readerPaths: ["Trading Knowledge I/Secrets of Forex 1.1 Course (debtfreedomfx.com)/Forex master.pdf"], title: "Secret of DebtFreedom Forex", year: 2006, blurb: "DebtFreedomFx, 2006 \u00b7 WMA 5 / 20 crossover, stop and reverse (run on the currency futures); the other indicator chapters give advice without a full rule" },
    { id: "dfxsec", sourceIds: [], readerPaths: ["Trading Knowledge I/Secrets of Forex 1.1 Course (debtfreedomfx.com)/Forex master.pdf"], title: "Secrets of Forex DebtFreedom, Version 1.1", year: 2007, blurb: "DebtFreedomFx.com Team · RSI14 with RSI3 together overbought / oversold; the stochastic and parabolic SAR chapters give no objective trigger" }] },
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
    "dfwma": {"type":"course_manual","people":[]},
    "dfxsec": {"type":"book","people":["DebtFreedomFx.com Team"]},
  },
} satisfies AuthorFile;
