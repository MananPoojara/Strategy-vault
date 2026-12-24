import type {AuthorFile} from '../author-files';

export default {
  order: 3380,
  author: { id: "jkvincent", name: "John Konnayil Vincent", tagline: "Profiting from Hedge Funds · quarterly asset-class ETF models", books: [
    { id: "vinphf", sourceIds: ["D080591"], readerPaths: [], title: "Profiting from Hedge Funds: Winning Strategies for the Little Guy", year: 2013, blurb: "Vincent · six asset-class ETFs each quarter: the two best of the previous quarter, or every one above its 200-day average, and the fixed Swensen mix · price only, dividends excluded" }] },
  identities: ["John Konnayil Vincent"],
  sourceReview: {
    "vinphf": {"type":"book","people":["John Konnayil Vincent"]},
  },
} satisfies AuthorFile;
