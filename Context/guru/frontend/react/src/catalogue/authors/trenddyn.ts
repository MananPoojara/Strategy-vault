import type {AuthorFile} from '../author-files';

export default {
  order: 3115,
  author: { id: "trenddyn", name: "Trend Dynamics (Tactical Entries 301)", tagline: "Day trading · Ron Rudman's 45-minute opening-range breakout", books: [
    { id: "rudorb", sourceIds: [], readerPaths: ["USB HDD 2/tRADING KNO-2/Trend Dynamics Professional Trading Course (trenddynamics.com)/Volume 3/Tactical Entries 301.pdf"], title: "Tactical Entries 301: Using Range Breakout Models to Reduce Risk", year: 2000, blurb: "Rudman: buy one tick above the first 45-minute high, stop one tick under its low, out at the close (the book's own results are hand-tallied subscriber trades on 12 NASDAQ stocks, not reproduced)" },
    { id: "utt302", sourceIds: [], readerPaths: ["USB HDD 2/tRADING KNO-2/Trend Dynamics Professional Trading Course (trenddynamics.com)/Volume 5/Unorthodox Trading Tactics 302.pdf"], title: "Unorthodox Trading Tactics 302: Line Extension Failure", year: 1999, blurb: "Trend Dynamics · Donchian 4-week in / 2-week out with a 2N stop, and Chande's pullback after a 20-day high with a $1,500 stop, on daily futures" },
    { id: "tdwrb", sourceIds: [], readerPaths: ["USB HDD 2/tRADING KNO-2/Trend Dynamics Professional Trading Course (trenddynamics.com)/Volume 1/Market Structure 201.pdf", "USB HDD 2/tRADING KNO-2/Trend Dynamics Professional Trading Course (trenddynamics.com)/Volume 1/Market Structure 101.pdf"], title: "Market Structure 201: How Major Trend Changes Develop", year: 1999, blurb: "Trend Dynamics LABs May/June 1999 (Thompson and Guevara) · a bar twice the previous range that closes through the 18-day point of change, stop at the turn, targets 1x, 1.5x and 2x that range, on 25 daily futures; the book reports how often each target was reached" }] },
  identities: ["Ron Rudman", "Jesse Thompson"],
  sourceReview: {
    "rudorb": {"type":"book","people":["Ron Rudman","Jesse Thompson"]},
    "utt302": {"type":"book","people":["Jesse Thompson"]},
    "tdwrb": {"type":"book","people":["Jesse Thompson"]},
  },
} satisfies AuthorFile;
