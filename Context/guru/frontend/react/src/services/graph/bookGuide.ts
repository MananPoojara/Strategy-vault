import type { UiNode } from "./model";

// The graph tags variants from their rules. A single variant can appear
// under several styles, so counts across branches are not additive.
export const definitions: Record<string, string> = {
  "style:unclassified": "No trading style has been assigned to these rules yet.",
  "style:trend_following":
    "These rules follow an established price direction, often using a moving-average crossover.",
  "style:breakout": "A move beyond a recent high, low or trading range triggers a signal.",
  "style:mean_reversion":
    "These rules look for a return toward a typical price after an unusually large move.",
  "style:seasonality":
    "These rules use recurring calendar patterns, such as weekdays, holidays or month-end.",
  "style:pattern": "These rules recognize price formations, such as gaps, inside bars or candlesticks.",
  "style:momentum": "These rules measure recent strength or weakness, often by ranking returns.",
  "style:breadth_intermarket":
    "These rules track how many stocks participate in a move or compare markets, such as stocks and bonds.",
  "style:volatility": "These rules use the size of price swings or a volatility measure such as the VIX.",
  "concept:unassigned": "These variants have no recorded subconcept. Choose an author to explore them.",
  "concept:limit_entry":
    "A limit order sets the highest buy price or lowest sell price that the rule accepts.",
  "concept:post_pub_decay": "This examines whether a strategy’s results weaken after its publication.",
  "concept:profit_target": "The rule exits when a trade reaches a specified gain.",
  "concept:scale_in": "The rule builds a position in several steps.",
  "concept:stop_loss": "The rule triggers an exit when a trade moves against it by a specified amount.",
  "concept:time_exit": "The rule exits at a set time or after a specified holding period.",
  "concept:trailing_stop":
    "The exit level follows favorable price moves and stays in place when price reverses.",
  "concept:volatility_compression": "Price swings narrow compared with an earlier period.",
};

export function countLabel(n: number, noun: string) {
  const plural = noun.endsWith("y") ? noun.slice(0, -1) + "ies" : noun + "s";
  return n + " " + (n === 1 ? noun : plural);
}

export function layerGuide(node: UiNode | undefined, author: boolean, kinds: string[]) {
  const counts = new Map<string, number>();
  for (const k of kinds) counts.set(k, (counts.get(k) ?? 0) + 1);
  const total = kinds.length;
  if (!node) {
    return author
      ? {
          heading: countLabel(total, "author"),
          text: "Choose an author to explore their books, strategies and variants across all trading styles.",
        }
      : {
          heading: countLabel(total, "category"),
          text: "Choose a category, then a subconcept to see its authors. Open the category list for definitions.",
        };
  }
  if (!total) return { heading: "End of branch", text: "No further entries in this book map." };
  const explanation = definitions[node.id];
  const heading = [
    ["concept", "subconcept"],
    ["guru", "author"],
    ["book", "book"],
    ["method", "strategy"],
    ["strategy", "variant"],
  ]
    .flatMap(([key, noun]) => (counts.has(key) ? [countLabel(counts.get(key)!, noun)] : []))
    .join(" · ");
  if (explanation) return { heading, text: explanation };
  const guidance: Partial<Record<UiNode["kind"], string>> = {
    guru: author
      ? "Choose a book to see its strategies."
      : "Only books linked to your selection appear here. Choose one to see its matching strategies.",
    book: "Each strategy groups related trading rules from this book. Choose one to see its variants.",
    method: "Each variant is a specific version of this strategy. Choose one to read its rules.",
  };
  return { heading, text: guidance[node.kind] || "Choose an entry to explore the next level." };
}
