import type {AuthorFile} from '../author-files';

export default {
  order: 3102,
  author: { id: "debtfreedomfx", name: "DebtFreedomFx.com Team", tagline: "Secrets of Forex DebtFreedom · WMA5/20 cross and RSI14 + RSI3 · run on daily index/ETF closes as a declared adaptation", books: [
    { id: "dfxsec", sourceIds: [], readerPaths: ["Trading Knowledge I/Secrets of Forex 1.1 Course (debtfreedomfx.com)/Forex master.pdf"], title: "Secrets of Forex DebtFreedom, Version 1.1", year: 2007, blurb: "DebtFreedomFx.com Team · WMA5 crossing WMA20 (stop and reverse on the next cross) and RSI14 with RSI3 together overbought / oversold; the stochastic and parabolic SAR chapters give no objective trigger" }] },
  identities: ["DebtFreedomFx.com Team"],
  profile: {
    "kind": "collection",
    "mastery": ["Forex indicator techniques"],
    "summary": "DebtFreedomFx.com Team published a Malaysian forex ebook of indicator techniques. This profile rests on that ebook only.",
    "known_for": ["Secrets of Forex DebtFreedom"],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "dfxsec": {"type":"book","people":["DebtFreedomFx.com Team"]},
  },
} satisfies AuthorFile;
