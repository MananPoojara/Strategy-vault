import type {AuthorFile} from '../author-files';

export default {
  order: 3111,
  author: { id: "nelliott", name: "Nicole Elliott", tagline: "Ichimoku charts · the 9/26 mid-price average crossover", books: [
    { id: "elliottichi", sourceIds: [], readerPaths: ["AAKASH/PC/Desktop Folders/DESKTOP/Ichimoku/Ichimoku Charts An Introduction.pdf"], title: "Ichimoku Charts: An Introduction to Ichimoku Kinko Clouds", year: 2007, blurb: "Elliott · Tenkan-sen (9) over Kijun-sen (26) of the daily mid-price; long above, short below, held until they reverse" }] },
  identities: ["Nicole Elliott"],
  sourceReview: {
    "elliottichi": {"type":"book","people":["Nicole Elliott"]},
  },
} satisfies AuthorFile;
