import type {AuthorFile} from '../author-files';

export default {
  order: 3390,
  author: { id: "yaotan", name: "Yao and Tan", tagline: "Neural-network currency forecasting", books: [
    { id: "yaotan", sourceIds: ["D055324"], title: "Neural Networks in Business: Techniques and Applications (ch. XII)", year: 2002, blurb: "Yao and Tan in Smith (ed.) · weekly Swiss franc trend-follow used as the comparison for a neural network; the network itself cannot be rebuilt from the text" }] },
  identities: ["Jingtao Yao", "Chew Lim Tan"],
  sourceReview: {
    "yaotan": {"type":"book","people":["Jingtao Yao","Chew Lim Tan"]},
  },
} satisfies AuthorFile;
