import type {AuthorFile} from '../author-files';

export default {
  order: 3119,
  author: { id: "angell", name: "Angell (Sniper Trading)", tagline: "Day trading · the LSS breakout-pivot day-of-week system", books: [
    { id: "anglss", sourceIds: [], readerPaths: ["Manan Pujara/books download/codex-recovery/workbook-mcp/incoming/12364-bc3141cddfdf.pdf"], title: "Sniper Trading: Correlazione prezzo-tempo e livelli d'intervento", year: 2002, blurb: "Angell: Monday and Friday buy, Wednesday sell, at the LSS breakout pivot when the 5-day strength and oscillator pass the book's tests; 50% stop, 65% trail, out at the close (the book's futures tests are not reproduced)" }] },
  identities: ["George Angell"],
  sourceReview: {
    "anglss": {"type":"book","people":["George Angell"]},
  },
} satisfies AuthorFile;
