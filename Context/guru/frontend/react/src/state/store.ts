import type {PristineStrategySnapshot} from '../services/pristine-presenter';
import type { ReadingModel } from "../pages/ReadingPage";
import type { Route } from "../app/routes";
import type { LibraryMarket } from "../services/library-market";
import type { OwnerIssue as SummaryIssue } from "../services/summary-loader";
import type { SearchAuthor } from "../services/library-search";
import type {SourceAccountView} from "../services/source-account";
import type {RuleVisualModel} from "../services/rule-evidence";
import type {UnitExposureView} from '../services/unit-exposure-report';
import type {StrategySettingsModel} from '../components/StrategySettings';
export interface ViewSnapshot {
  revision: number;
  loading: boolean;
  html: string;
  error: string | null;
  route: Route | null;
  status: string;
  state: Record<string, string>;
  home: HomeModel | null;
  reading: ReadingModel | null;
  strategyAccount?: SourceAccountView | null;
  strategyUnit?: UnitExposureView | null;
  strategyPristine?: PristineStrategySnapshot | null;
  strategyRules?: RuleVisualModel | null;
  strategySettings?: StrategySettingsModel | null;
}
export interface PageInfo {
  page: number;
  pages: number;
  total: number;
  key: string;
  label: string;
  /** Cards on screen and the requested limit ("Show 24 more"). */
  shown?: number;
  limit?: number;
}
export interface BookCard {
  scope?: string;
  id: string;
  kind: string;
  title: string;
  author: string;
  summary: string;
  year: string;
  categories: string[];
  href: string;
  live: boolean;
  /** Official cover image (data/covers), or "" when none: the card then sets a typographic cover. */
  cover?: string;
  progressStatus?: string;
  progressLabel?: string;
  progressReason?: string;
}
export interface AuthorCard {
  curated: boolean;
  id: string;
  name: string;
  href: string;
  photo: string;
  initials: string;
  tagline: string;
  preview: string;
  entries: number;
  catalogue: number;
  reading: number;
  families: number;
  available: number;
  availableContext?: string;
  contextChanged?: boolean;
  openLabel?: string;
  status: string;
  statusTitle: string;
  statusText: string;
  sharpe: string | null;
  /** Year span of the author's catalogue books, e.g. "1995 to 2020". */
  years?: string;
  firstYear?: number | null;
  /** Same reading as the Type filter: a person, else a research house / collection. */
  person?: boolean;
  /** Up to three books with the most strategies; src is empty when no cover image is held. */
  covers?: { id: string; title: string; src: string }[];
}
export interface LandingBook { id: string; title: string; author: string; guru: string; year: number | null; strategies: number; backtested: number; cover: string; href: string }
export interface LandingModel {
  reader: LandingBook[];
  faces: { id: string; name: string; photo: string; href: string; strategies: number }[];
  covers: LandingBook[];
  asOf: string;
}
export interface HomeModel {
  /** Per filter option, how many authors (or books in the Books view) choosing it would show. */
  filterCounts?: Record<string, Record<string, number>>;
  /** The unfiltered library scope, for "showing N of M". */
  totals?: {people: number; collections: number; books: number};
  marketChoices?: {in: {ticker: string; name: string}[]; us: {ticker: string; name: string}[]};
  identifiedAuthors?: number;
  listedPeople?: number;
  libraryTotals?: {books: number; otherSources: number; authors: number};
  /** Q534: both totals, always shown together (see library-progress.ts). */
  counts?: {strategies: number; strategiesBacktested: number; variants: number; variantsWithResult: number; books: number; authors: number; grouping: string; catalogue: {bookEntries: number; booksCoded: number; booksBacktested: number; profiles: number; profilesBacktested: number}; asOf: {id: string; when: string; text: string}};
  strategiesFound?: number;
  backtestedStrategies?: number;
  progressCurrent?: boolean;
  summaryIssues?: SummaryIssue[];
  /** Backtests are still on their way; library counts come from static files and are already final. */
  resultsPending?: boolean;
  market: LibraryMarket;
  implementedMethods: number;
  enabledVariants: number;
  implementedBooks: number;
  curatedAuthors: number;
  scope: string;
  inventoryGroups: number;
  inventoryEntries: number;
  authors: number;
  entries: number;
  families: number;
  symbol: string;
  symbolCount: number;
  basket: boolean;
  authorCards: AuthorCard[];
  searchAuthors?: SearchAuthor[];
  bookCards: BookCard[];
  page: PageInfo;
  query: string;
  category: string;
  view: string;
  indices: { ticker: string; name: string }[];
  etfs?: { ticker: string; name: string }[];
  baskets: { id: string; name: string; symbols: string[] }[];
  symbols: { ticker: string; name: string }[];
  usAvailable: boolean;
  guilloche: string;
  connorsLink: string;
  strategiesLink: string;
}
export function createStore() {
  let generation = 0;
  let snapshot: ViewSnapshot = {
    revision: 0,
    loading: true,
    html: "",
    error: null,
    route: null,
    status: "Loading",
    state: {},
    home: null,
    reading: null,
  };
  const listeners = new Set<() => void>();
  const notify = () => listeners.forEach((listener) => listener());
  return {
    getSnapshot: () => snapshot,
    subscribe: (listener: () => void) => {
      listeners.add(listener);
      return () => {
        listeners.delete(listener);
      };
    },
    begin: (_path: string) => {
      generation++;
      snapshot = { ...snapshot, loading: true, error: null };
      notify();
      return generation;
    },
    commit: (ticket: number, patch: Partial<ViewSnapshot>) => {
      if (ticket !== generation) return false;
      snapshot = {
        ...snapshot,
        ...patch,
        revision: ticket,
        loading: false,
        error: null,
      };
      notify();
      return true;
    },
    /** Update the page in place (a backtest arrived): no remount, no loader, nothing lost on screen. */
    fill: (ticket: number, patch: Partial<ViewSnapshot>) => {
      if (ticket !== generation) return false;
      snapshot = { ...snapshot, ...patch };
      notify();
      return true;
    },
    fail: (ticket: number, error: string) => {
      if (ticket !== generation) return false;
      snapshot = {
        ...snapshot,
        revision: ticket,
        loading: false,
        error,
        html: "",
        home: null,
        reading: null,
        strategyAccount: null,
        strategyUnit: null,
        strategyPristine: null,
        strategyRules: null,
        strategySettings: null,
      };
      notify();
      return true;
    },
  };
}
export const vaultStore = createStore();
