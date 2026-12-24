import type {AuthorFile} from '../author-files';

export default {
  order: 3391,
  author: { id: "cisraelsen", name: "Craig L. Israelsen", tagline: "7Twelve · twelve funds in equal parts", books: [
    { id: "cisr", sourceIds: ["D044882"], readerPaths: [], title: "7Twelve: A Diversified Investment Portfolio with a Plan", year: 2010, blurb: "Israelsen · twelve ETFs in equal parts, rebalanced yearly, with age-based variants · price only, dividends and interest excluded" }] },
  identities: ["Craig L. Israelsen"],
  sourceReview: {
    "cisr": {"type":"book","people":["Craig L. Israelsen"]},
  },
} satisfies AuthorFile;
