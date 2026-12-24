import type {AuthorFile} from '../author-files';

export default {
  order: 3390,
  author: { id: "trobbins", name: "Tony Robbins", tagline: "MONEY Master the Game · the All Seasons asset mix", books: [
    { id: "rbmm", sourceIds: ["D072434"], readerPaths: [], title: "MONEY Master the Game: 7 Simple Steps to Financial Freedom", year: 2014, blurb: "Robbins · the All Seasons mix of stock, Treasury, gold and commodity ETFs, rebalanced yearly · price only, dividends and interest excluded" }] },
  identities: ["Tony Robbins"],
  sourceReview: {
    "rbmm": {"type":"book","people":["Tony Robbins"]},
  },
} satisfies AuthorFile;
