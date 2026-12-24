import type {AuthorFile} from '../author-files';

export default {
  order: 3400,
  author: { id: "xing", name: "Haipeng Xing", tagline: "Optimal pairs trading", books: [
    { id: "xingfap", sourceIds: ["D034063"], title: "Frontiers of Asset Pricing (pairs trading with transaction costs)", year: 2022, blurb: "Xing et al. · the two-standard-deviation comparison rule on six named US stock pairs, tested 2014 to 2016" }] },
  identities: ["Haipeng Xing"],
  sourceReview: {
    "xingfap": {"type":"book","people":["Haipeng Xing"]},
  },
} satisfies AuthorFile;
