import type {AuthorFile} from '../author-files';

export default {
  order: 3115,
  author: { id: "daveatkinson", name: "Dave Atkinson", tagline: "Black Dog Trading System · Standard Entry Signal · run on daily currency futures as a declared adaptation", books: [
    { id: "bdses", sourceIds: [], readerPaths: ["Black Dog System 2009 (blackdogsystem.co.uk)/BLACK DOG INSTRUCTIONS 24 FEB 09.pdf"], title: "Black Dog Trading System: A Simple Introduction", year: 2009, blurb: "Dave Atkinson · the Standard Entry Signal: Black Dog direction, SES and MACD agreeing, close beyond the 50-EMA high/low channel, entry two pips beyond the signal bar, MACD / EMA7 cross exit, 50-pip disaster stop; the other methods in the manual are not coded" }] },
  identities: ["Dave Atkinson"],
  profile: {
    "kind": "collection",
    "mastery": ["Forex trend systems"],
    "summary": "Dave Atkinson wrote a forex trading-system manual. This profile rests on that book only.",
    "known_for": ["Black Dog Trading System"],
    "sources": [],
    "confidence": "low"
  },
  sourceReview: {
    "bdses": {"type":"book","people":["Dave Atkinson"]},
  },
} satisfies AuthorFile;
