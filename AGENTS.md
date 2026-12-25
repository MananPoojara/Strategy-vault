# Strategy Vault collaboration

- Work on `Manan` for Manan's changes, or a separate branch for another developer.
- Never commit or push directly to `main`. Never force-push a shared branch.
- Run `scripts/install-hooks.sh` on each checkout.
- The active frontend is `Context/guru/frontend/react`; add pages in JSX/TSX and register them in `src/app/custom-pages.ts`.
- Historical HTML presentations are retained as reference; they are not the production entry point.
- Preserve existing design, account roles, source-review notices and instrument admission rules.
- Do not publish results where the required rules or data are unresolved. A catalogue registration is not verification.
- Stock methods require actual stocks. An index cannot substitute for a stock universe, and a cash index cannot substitute for ETF/options/futures prices.
- Raw market data, PDFs, database contents, local `.env`, generated result files and private conversations stay outside Git. Runtime datasets mount read-only.
- Do not write to the original research or market-data shares. Keep build/test concurrency bounded; no whole-corpus backtest at startup.
- Verify frontend changes with type checking, the React tests and appropriate real-browser checks. Do not change Rust strategy calculations as part of presentation work.
- Keep verified source rules, declared adaptations, simulated results and book-reported figures clearly separate.

## Protected user-requested features

These were removed by accident when other branches were merged. Keep them when merging or rebasing, and do not ship a build whose guard test fails.

- Graph **Play film** button and its two audio files (`src/pages/graph/vault-film.mp3`, `adrift.mp3`). Guard: `tests/book-film.test.ts`.
- Graph **Open in Vault / Open in Strategy Vault** smooth switch (25 Dec 2026): `openReport` in `src/pages/graph/BookAtlas.tsx` finishes the view transition once the graph leaves the page (never waits for `requestAnimationFrame`, which froze clicks for 4 s), plus the `vt-open-vault` animation in `src/styles.css`. Guard: `tests/graph-open-vault.test.ts`.

## Lead and handoff

- Claude is the active lead as of 16 November 2026, following the user's explicit handover from Codex. A later user instruction controls ownership. Only the active lead integrates and pushes; collaborators use separate worktrees and do not edit the lead's working tree.
- At the start of a session, read `CLAUDE-RESUME-2026-11-16.md`, then the `RESUME HERE` section of `HANDOFF.md` in the private project workspace. `CODEX-CONTINUE.md` retains the earlier run history. Recheck dated status against the checkout and runtime. Before stopping or at a usage limit, update the handoff section and append a dated log line without removing history.
- Integrate in a separate worktree and fast-forward the authoritative `Manan` checkout after review; do not switch its branch. Run bounded builds and verification as described in the handoff.
- Do not change calculations or deploy without the user's approval. Compare before and after results for affected existing strategies. Cite source pages, obtain an independent check, and label adaptations and unresolved data honestly.
- Preserve old runs and datasets unless the user authorizes deletion. Check available disk and memory before heavy work; do not assume old status counts or tmux sessions are current.

- User preference (14 November 2026): run subagents with `gpt-6.1-terra` and `model_reasoning_effort="high"`; use the tmux `vault:wall` grid for visible lanes, keeping source reviews in separate worktrees and heavy jobs under `authors/heavy`.
