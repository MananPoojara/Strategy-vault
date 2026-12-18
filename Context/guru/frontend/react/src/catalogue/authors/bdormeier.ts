import type {AuthorFile} from '../author-files';

export default {
  order: 1930,
  author: { id: "bdormeier", name: "Buff Dormeier", tagline: "Volume-weighted averages · the 5/20-day VWMA crossover runs here", books: [
    { id: "bdvwma", sourceIds: [], readerPaths: ["USB HDD 2/tRADING KNO-2/Las Vegas 2005 Traders Expo Presentation CD/AutoPlay/Docs/Dormeier Handout.pdf"], title: "Buff Up Your Moving Averages (Las Vegas Traders Expo 2005 handout)", year: 2005, blurb: "Dormeier · 5-day vs 20-day volume-weighted average crossover, long and short; simple averages as his control test; the VPCI version is held" },
    { id: "ivavpci", sourceIds: [], readerPaths: ["#Process/Mastersheets/Readings/Research/VIKAS/Investing with Volume Analysis_ Identify, Follow, and Profit from Trends ( PDFDrive.com ).pdf"], title: "Investing with Volume Analysis", year: 2011, blurb: "Dormeier, 2011 · ch.17 study: the 5/20-day moving-average crossover, long and short, plain and kept only when the VPCI confirms; the Trend Thrust Indicator has no printed formula for its signal line and is not coded" }] },
  identities: ["Buff Dormeier"],
  sourceReview: {
    "bdvwma": {"type":"other","people":["Buff Dormeier"]},
    "ivavpci": {"type":"book","people":["Buff Dormeier"]},
  },
} satisfies AuthorFile;
