import type {AuthorFile} from '../author-files';

export default {
  order: 3129,
  author: { id: "smcdonald", name: "Sean T. McDonald (The Market BIOS Manual)", tagline: "Sequential patterns · the Inside Inverse", books: [
    { id: "mbios", sourceIds: [], readerPaths: ["USB HDD 2/tRADING KNO-2/Sean T.McDonald - The Market Bios Manual/The Market Bios Manual by Sean T. Mcdonald.pdf"], title: "The Market BIOS Manual: Unlocking the Market's Hidden Genetic Code", year: 2005, blurb: "McDonald: the Inside Inverse (stop orders beyond Day 1, stop-and-reverse at the Day 2 close); the rule is coded but held live on SPY (four counted readings); the book gives chart examples only" }] },
  identities: ["Sean T. McDonald"],
  sourceReview: {
    "mbios": {"type":"book","people":["Sean T. McDonald"]},
  },
} satisfies AuthorFile;
