import type {AuthorFile} from '../author-files';

export default {
  order: 3403,
  author: { id: "sachelis", name: "Steven B. Achelis", tagline: "Technical Analysis from A to Z · signals from breadth, put/call, interest rates and momentum", books: [
    { id: "sbaaz", sourceIds: ["D016473"], readerPaths: ["Kripal Sir/KRIPAL OLD Hard Disk/PHONE/photos/102PHOTO/Stock Books A-F/Achelis, Steven - Technical Analysis From A To Z.pdf"], title: "Technical Analysis from A to Z", year: 2001, blurb: "Steven B. Achelis · nine signal rules: put/call ratio, prime rate, NYSE advance/decline figures, Arms Index, new highs minus new lows, 12-day rate of change and STIX" }] },
  identities: ["Steven B. Achelis", "Steven Achelis"],
  sourceReview: {
    "sbaaz": {"type":"book","people":["Steven B. Achelis"]},
  },
} satisfies AuthorFile;
