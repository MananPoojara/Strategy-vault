import type {AuthorFile} from '../author-files';

export default {
  order: 3117,
  author: { id: "graifer", name: "Graifer & Schumacher (Techniques of Tape Reading)", tagline: "Day trading · the opening-range break setup", books: [
    { id: "gsorb", sourceIds: [], readerPaths: ["#Trash/Heet/Trading Books 1/Vadym Graifer, C.Schumacher - Techniques of Tape Reading/Vadym Graifer, C.Schumacher - Techniques of Tape Reading.pdf"], title: "Techniques of Tape Reading", year: 2003, blurb: "Graifer & Schumacher: trade the break of the first minutes' range, stop at the far edge, 1:1 target (worked examples on Nasdaq stocks only, no performance table)" }] },
  identities: ["Vadym Graifer", "C. Schumacher"],
  sourceReview: {
    "gsorb": {"type":"book","people":["Vadym Graifer","C. Schumacher"]},
  },
} satisfies AuthorFile;
