/** The closed ontology of the indicator cosmos (docs/kg/KG_SCHEMA.md). Version it: a new node kind, edge type, pattern, need or
 *  placement is a new version, and the verifier (verify.ts G3) rejects anything not listed here. */
export const ONTOLOGY = {
  "ontology": "strategy-vault-indicator-cosmos",
  "version": "1.0.0",
  "scope": "Indicators lab: the indicator catalogue and the default entry/exit rules built on it. Deterministic only (no model-derived edges in 1.x).",
  "node_kinds": {
    "indicator": {
      "id": "indicator:<catalogue id>",
      "source": "GET /api/lab/catalogue indicators[].id (backend/src/lab/catalogue.rs all())",
      "attrs": [
        "name",
        "category",
        "placement",
        "computed",
        "outputs",
        "params",
        "definition",
        "note",
        "tv_name",
        "ab_name",
        "rule_source"
      ]
    },
    "category": {
      "id": "category:<slug of catalogue category>",
      "source": "indicators[].category",
      "attrs": [
        "name"
      ]
    },
    "data_need": {
      "id": "need:<key>",
      "source": "indicators[].needs keys whose value is true",
      "attrs": [
        "name"
      ]
    },
    "placement": {
      "id": "placement:<price|pane>",
      "source": "indicators[].placement",
      "attrs": [
        "name"
      ]
    },
    "rule_pattern": {
      "id": "pattern:<slug>",
      "source": "classifier over INDICATOR_RULES and firstRule (KG_SCHEMA.md §4)",
      "attrs": [
        "name",
        "takes_level"
      ]
    },
    "level": {
      "id": "level:<canonical number>",
      "source": "rhs.value of level rules, kept as a node when used by >= level_node_min_uses rule edges",
      "attrs": [
        "value"
      ]
    },
    "exit_preset": {
      "id": "exit_preset:<preset id>",
      "source": "frontend/react/src/features/lab/rule-tree.ts EXIT_PRESETS[].id",
      "attrs": [
        "name"
      ]
    }
  },
  "edge_types": {
    "deterministic": {
      "in_category": {
        "from": "indicator",
        "to": "category",
        "cardinality": "exactly one per indicator"
      },
      "placed_on": {
        "from": "indicator",
        "to": "placement",
        "cardinality": "exactly one per indicator"
      },
      "needs_data": {
        "from": "indicator",
        "to": "data_need",
        "cardinality": "zero or more"
      },
      "built_from": {
        "from": "indicator",
        "to": "indicator",
        "rule": "the indicator's definition text calls the other catalogue id as a function: <id>( after a word boundary; self excluded"
      },
      "enters_on": {
        "from": "indicator",
        "to": "rule_pattern",
        "attrs": [
          "rule_source",
          "level",
          "bars",
          "output"
        ],
        "cardinality": "exactly one per computed indicator"
      },
      "exits_on": {
        "from": "indicator",
        "to": "rule_pattern",
        "attrs": [
          "rule_source",
          "level",
          "bars",
          "output"
        ],
        "cardinality": "exactly one per computed indicator (pattern:no_exit when it has none)"
      },
      "uses_level": {
        "from": "indicator",
        "to": "level",
        "attrs": [
          "side"
        ],
        "rule": "only for levels that are nodes"
      },
      "closes_no_exit": {
        "from": "exit_preset",
        "to": "rule_pattern",
        "rule": "every ready-made exit links to pattern:no_exit only"
      }
    },
    "model_derived": {}
  },
  "rule_source": {
    "explicit": "the indicator's own entry in frontend/react/src/features/lab/indicator-rules.ts INDICATOR_RULES",
    "generic": "frontend/react/src/features/lab/defaults.ts firstRule fallback (entry only; exit is pattern:no_exit)"
  },
  "rule_patterns": {
    "cross_above_level": {
      "name": "Crosses above a level",
      "takes_level": true
    },
    "cross_below_level": {
      "name": "Crosses below a level",
      "takes_level": true
    },
    "equals_level": {
      "name": "Equals a level (signal flag)",
      "takes_level": true
    },
    "above_level": {
      "name": "Above a level",
      "takes_level": true
    },
    "below_level": {
      "name": "Below a level",
      "takes_level": true
    },
    "price_cross_above_line": {
      "name": "Price crosses above the line",
      "takes_level": false
    },
    "price_cross_below_line": {
      "name": "Price crosses below the line",
      "takes_level": false
    },
    "price_above_line": {
      "name": "Price above the line",
      "takes_level": false
    },
    "price_below_line": {
      "name": "Price below the line",
      "takes_level": false
    },
    "cross_above_own_output": {
      "name": "Crosses above its own signal line",
      "takes_level": false
    },
    "cross_below_own_output": {
      "name": "Crosses below its own signal line",
      "takes_level": false
    },
    "equals_price": {
      "name": "Equals a price (dot at high / low)",
      "takes_level": false
    },
    "rising_bars": {
      "name": "Rising for N bars",
      "takes_level": false
    },
    "falling_bars": {
      "name": "Falling for N bars",
      "takes_level": false
    },
    "sequence": {
      "name": "A then B within N bars",
      "takes_level": false
    },
    "any_of": {
      "name": "Any of several signals",
      "takes_level": false
    },
    "no_exit": {
      "name": "No exit of its own",
      "takes_level": false
    }
  },
  "operator_aliases": {
    "crosses_above": "cross_above",
    "crosses_below": "cross_below",
    "=": "equals",
    ">": "above",
    ">=": "above",
    "<": "below",
    "<=": "below"
  },
  "price_sources": [
    "close",
    "open",
    "high",
    "low",
    "hl2",
    "hlc3",
    "ohlc4",
    "oc2",
    "volume"
  ],
  "level_node_min_uses": 5,
  "data_needs": [
    "volume",
    "intraday",
    "breadth",
    "second_symbol",
    "fundamentals",
    "derivatives",
    "onchain",
    "order_flow",
    "order_book"
  ],
  "placements": [
    "price",
    "pane"
  ],
  "receipt_fields": [
    "source_ref",
    "verbatim_quote",
    "source_kind",
    "evidence_type",
    "status"
  ],
  "source_kinds": [
    "engine_catalogue",
    "frontend_source"
  ],
  "evidence_types": [
    "explicit"
  ],
  "statuses": [
    "verified",
    "review_flagged",
    "rejected"
  ]
} as const;
export type PatternId = keyof typeof ONTOLOGY.rule_patterns;
export type NodeKind = keyof typeof ONTOLOGY.node_kinds;
export type EdgeType = keyof typeof ONTOLOGY.edge_types.deterministic;
