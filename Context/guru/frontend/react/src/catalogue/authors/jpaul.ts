import type {AuthorFile} from '../author-files';

export default {
  order: 3125,
  author: { id: "jpaul", name: "John Paul (Day Trade to Win)", tagline: "E-mini S&P scalping · odd-point price levels", books: [
    { id: "dttw", sourceIds: [], readerPaths: ["Trading Courses,Seminars,Videos/John Paul - Day Trade to Win E-Course (daytradetowin.com)/ecoursebonus_FT.pdf"], title: "Day Trade to Win E-Course", year: 2009, blurb: "Paul: fade the next odd-point ES level 0.25 beyond it after penetrating the last, 2-tick target, 3-point stop, 9:40 to 12:00 ET (annotated chart examples only, no results table)" }] },
  identities: ["John Paul"],
  sourceReview: {
    "dttw": {"type":"course_manual","people":["John Paul"]},
  },
} satisfies AuthorFile;
