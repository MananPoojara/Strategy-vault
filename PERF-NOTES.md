# PERF-1 (10 Dec 2026): one engine summary request, where the time goes and what changed

Scope: the wall time of a whole-catalogue summary (`/api/guru/<guru>/summary`), plus readiness. I changed only how the work is
scheduled, loaded and cached. No calculation changed. All 291 compared responses are byte-identical (see "Verification").

## Method
- Release binaries were built in `rust:1.97-bookworm`, the same way as the lead's `build-bw.sh`, pinned to cores 40-47.
  - base = HEAD 9ba7413d.
  - new = this branch.
- Scratch engines:
  - Image `strategy-vault-engine:migr-20261209` with the binary bind-mounted read-only.
  - The same read-only data mounts as compose.
  - **No capture store**, so every summary is computed live.
  - cpuset 40-47 and cpus 8, the same core count as the live engines. mem 12g. No published ports; reached on the container IP.
  - One engine at a time. Each configuration starts from a fresh engine.
- Scripts are in `../perf-1210-run/`:
  - `build-bw.sh` and `start-engine.sh`.
  - `cmp-fp.py`, a copy of `api-fingerprint.py` aimed at one scratch engine.
  - `run-compare.sh`, `run-a8.sh` and `run-final.sh`.
  - `coord8.py` (the coordinator's 8 slow requests) and `ab.sh`.
  - `instrument.py`, with `analyse*.py`.
- Profiling: `perf` was not usable. `perf_event_paranoid` is 4, and I did not try to work around it with a privileged container.
  Instead I added timing instrumentation behind `VAULT_PERF_TRACE`, in profiling copies of the source only
  (`../perf-1210-run/src-prof*`, not committed). It records:
  - per-definition wall time and the backtest share;
  - time in the per-day file readers (atomic counters);
  - basket member loading (catalogue, read and add time).

## Findings
Request: connors summary, NIFTY 50, 2010-01-01..2020-09-11, cost=0.01; 5,870 definitions. Base wall time: 96 s.
1. **Worker cap.** `summary_until` already used scoped workers, but `available_parallelism().min(4)` capped them at 4.
   All 4 workers were busy about 95 s each: 383 s of CPU in total. Because of the cap, 8 cores could not help.
2. **The single malloc arena serializes parallel work.** `MALLOC_ARENA_MAX=1` (Q39) puts every allocation behind one lock.
   GLD summary, new binary, on a fresh engine:

   | | 2 workers | 4 workers | 8 workers |
   |---|---|---|---|
   | 1 arena | 9.5 s | 9.2 s | 11.4 s |
   | 8 arenas | 6.7 s | 4.1 s | 2.1 s |

   With one arena, more workers make it **slower**. This is why "8 cores did not change anything" and why a summary behaves as
   if it ran on one core. Single-definition requests late in a long sequence (e.g. lkqts on a stock: 9.5 s, but 0.14 s on a
   fresh engine) also run 5x faster with 8 arenas, which points at an allocator heap that degrades as it fragments.
3. **99% of the time is in the backtests** (`selected_backtest_costs`). Admission, stats and JSON together take 3.3 s of CPU.
4. **68% of the CPU re-read and re-parsed the same intraday files.** Each call opens, seeks, reads and parses the CSV:
   - `intraday::Minutes::day`: 261 s over 630,016 calls.
   - `Minutes::fut_day`: 92 s over 456,527 calls. Its volume column is a second read and parse of the same block.
   - `options::Chain::day`: 42 s over 43,737 calls.

   These blocks are pure functions of read-only files. The files are dated 24 Oct and 17 Nov; the 21:00 job does not touch
   them. The day index is read once at load, so the engine already assumes the files do not change while it runs.
5. **US basket rules wait on a cold basket load.** Examples: alpha_weekly_mr, hmrw_sp500_rotation, dgstt, gh52w, cjlmom and
   jtwl. The first summary of a calendar loads 1,802 us_sp500 member files one by one, under a mutex. This costs ~19 s
   (cold minus warm time of the slowest rule), and every basket rule of the summary waits for it.
6. **Readiness is a sequential loop over the catalogue.** For example, SPY 2010-2020 takes 20 s; the Norgate contexts take
   ~4.6 s each.
7. **Remaining critical paths are calculation code, left untouched.**
   - `dmpub_epfft1`: 23 s on NIFTY 50 full history (FFT on minute bars). It sets the floor of the NIFTY 50 full summaries
     (~27 s).
   - `hbqts_dema16_8`: 14 s for 2010-2020. The time is in `unit_exposure_report::build`, which uses exact arithmetic.
   - `alpha_weekly_mr`: ~5 s when warm.

## Change (branch claude/perf-1210)
- **main.rs** `summary_workers()`: one worker per core the process may use. `available_parallelism` follows the cpuset and
  the CPU quota. `VAULT_SUMMARY_WORKERS` (1-64) overrides this. Rows are still reassembled in catalogue order, and
  stop/progress handling is unchanged.
- **main.rs** `ordered_parallel_map`: a scoped worker pool that returns its results in index order.
  - `readiness_json` rows now use it, on `readiness_workers()`: half the engine's cores, at least 1, so a single /run on
    the same light lane is not starved. `VAULT_READINESS_WORKERS` (1-64) overrides it. These are the same admission and
    structural checks that the summary workers already run off the request thread.
- **intraday.rs** `MinuteCache` / `DayCache`: per minute series, shared by `cut_at` copies.
  - It keeps the parsed bars of a day block, and the parsed volume column for `fut_day`, after the first read. The key is the
    date.
  - The minute cut, the FUT1 shift (a thread-local set per run) and the daily-range check still run on every call, on an
    identical copy.
  - **File stamp (review item 1).** When the series loads, together with its day index, the file's (device, inode, length,
    mtime, ctime, all with nanoseconds) is recorded.
    - Every access compares the file with that stamp. A changed or vanished file is **refused**: the existing "no minutes
      for this day" (None) or empty-chain path, because the old day offsets are invalid too. Nothing cached is served for
      it, with the cache on or off.
    - The stamp is compared again after a read, so a read torn by a concurrent rewrite is refused and never kept.
  - Only a successful parse is kept. An I/O error, or a block that parses to None (`Some(None)`), is returned and read again
    next time.
  - `VAULT_DAY_CACHE=0` keeps nothing. The stamp checks still apply, so cache on and off return the same values.
- **options.rs** `Chain`: the same `DayCache`, for each day's sorted chain.
- **books/rotation.rs** `members()`: the member files are read, sha-verified and parsed on the workers, 8 files per worker
  per chunk. They are then added in basket order, so the rows, the order and the first error are the same as before.
  Memory is bounded to one chunk.
- **webapp/compose.yaml**: `MALLOC_ARENA_MAX: '${VAULT_MALLOC_ARENAS:-1}'` on both engines. The default 1 keeps Q39.
  - The engine image itself carries `MALLOC_ARENA_MAX=1`, so engine-us needs the line too.
  - On the 8-core server, set `VAULT_MALLOC_ARENAS=8` in the runtime `.env`.

## Verification (outputs)
- Request set, per region:
  - every captured endpoint in `live-captures/current/INDEX.json` (242: summaries and readiness);
  - `/api/gurus` and `/api/tickers`;
  - the cost=0.01 computed variant per guru (as `api-fingerprint.py computed`);
  - **38 extra requests**: 25 summaries across connors, ross, chande and pristine on NIFTYBANK, NIFTYIT, NIFTYMIDCAP100,
    MIDCAPSELECT, HDFCBANK, TCS, ZEEL, INFY, SBIN, SPY, QQQ, NDX, SPX, MSFT, &ES, &GC, IWM, DJI, GLD and AAPL, with other
    periods and costs; 3 readiness; 10 single runs of the minute, option and basket rules the cache touches.
- In total: **291 requests (India 91, US 200)**, each compared on status, byte count and sha256.
- **Byte differences vs base: 0** for every build at 1 and at 8 arenas: commit 0015d4aa (`guru-new4`) and the final
  review-fix binary (`guru-new5`, sha256 525a1487...).
- The coordinator's 8 slow live requests (cost=0.017): **0 differences** across base, 0015d4aa and the final binary.
- `cargo test --release` on the final code, via authors/heavy, with `VAULT_IDX`, `VAULT_US`, `VAULT_M1_DIR` and
  `VAULT_NATIVE_TEST_DIR` set: **1,858 passed, 0 failed, 98 ignored**. These are the 1,851 earlier tests plus 7 PERF-1
  tests. Log: `../perf-1210-run/cargo-test-final.log`.
- The 7 PERF-1 tests:
  - `ordered_parallel_map` keeps index order under uneven work.
  - A failed read or a failed parse is not kept, and a torn read is refused and not kept.
  - Cache on and off give the same values for `Minutes::day`, for `fut_day` (minutes and volumes) and for `Chain::day`.
  - A minute file, and separately a chain file, rewritten in place after load (same length, different close) is refused
    and never answered with the cached old value, with the cache on or off.

## Timings at 8 cores (seconds per request, same 291 requests, fresh engine per region)

| config | all p50 | all p90 | all max | all sum | summaries p50 | summaries p90 | summaries max |
|---|---|---|---|---|---|---|---|
| base (HEAD, 1 arena = live today) | 0.85 | 9.46 | 280.9 | 2,588 | 1.17 | 12.35 | 280.9 |
| new, 1 arena | 0.38 | 10.60 | 147.7 | 1,072 | 0.60 | 13.58 | 147.7 |
| new 0015d4aa, 8 arenas | 0.34 | 2.02 | 27.6 | 297 | 0.60 | 2.53 | 27.6 |
| **final (review fixes), 8 arenas** | **0.40** | **2.04** | **29.9** | **323** | **0.60** | **2.71** | **29.9** |

Two review fixes cost ~9% of the total: the stamp check (one `stat` per day access) and the readiness worker cap (readiness
now uses 4 workers instead of 8).

With 1 arena, the mid-size summaries get ~13% slower: p90 goes from 9.5 to 10.6 s. The cause is allocator contention from
8 workers on one arena. Do not ship the binary without the arena setting.

### The coordinator's 8 slowest live requests (cost=0.017)

| request | live before | scratch base | new, 1 arena | 0015d4aa, 8 arenas | final, 8 arenas |
|---|---|---|---|---|---|
| in NIFTY 50 2010-2020 | 104.0 | 95.2 | 23.3 | 7.7 | **7.8** |
| in NIFTY 50 full | 267.5 | 254.4 | 66.5 | 27.5 | **27.9** |
| in NIFTYBANK full | 290.3 | 273.3 | 144.2 | 12.6 | **12.9** |
| in NIFTY 50 from 2000 | 260.4 | 249.2 | 55.0 | 27.1 | **27.3** |
| us SPX 2010-2020 | 76.6 | 68.4 | 15.8 | 2.7 | **2.4** |
| us SPY 2010-2020 (cold basket load) | 121.6 | 112.4 | 73.4 | 10.5 | **11.0** |
| us SPX full | 140.4 | 127.5 | 29.2 | 5.5 | **5.5** |
| us SPY full | 215.4 | 196.6 | 49.1 | 7.1 | **6.2** |
| sum | 1,476 | 1,377 | 457 | 101 | **101** |

### /run latency while 2 heavy summaries and 1 whole-catalogue readiness run at once (review item 2)
Setup (`runload.py`, US engine, 8 cores):
- Every request carries a unique cost, so nothing is served from the cache.
- Warm-up first: one SPY summary and one SPX summary, so day caches and the basket load are already in place.
- Then, for 120 s: SPY and SPX summaries loop on the heavy lane, and a whole-catalogue SPY readiness loops on the light lane.
- A `/run?id=f1a&ticker=SPY` is sent every 0.3 s throughout.

| config | idle /run p50 | under load: n | p50 | p90 | max | background done (summaries / readiness) |
|---|---|---|---|---|---|---|
| base, 1 arena (live today) | 0.027 s | 166 | 0.345 s | 0.502 s | 0.632 s | 2 / 21 |
| 0015d4aa, 8 arenas, readiness on 8 workers | 0.022 s | 299 | 0.076 s | 0.109 s | 0.262 s | 21 / 163 |
| **final, 8 arenas, readiness on 4 workers** | 0.023 s | 304 | **0.071 s** | **0.099 s** | **0.163 s** | 21 / 154 |

## Memory (docker stats peak over the whole request set, 12 GiB limit)

| | base | new, 1 arena | 0015d4aa, 8 arenas | final, 8 arenas |
|---|---|---|---|---|
| India | 1.43 GiB | 1.49 GiB | 1.43 GiB | 1.46 GiB |
| US | 2.80 GiB | 2.87 GiB | 3.07 GiB | 2.65 GiB |

The caches are bounded by the minute and option days actually read: about 40 bytes per minute bar and about 90 bytes per
option row. Across the runs, peak RSS with 8 arenas stays within about 10% of base (2.65-3.07 GiB on US). That is far inside 12 GiB, but it would not fit the PC's old 3 GiB
limit, which is why the compose default stays at 1. Q39 measured fragmentation growth over long uptimes, and this run does
not cover that. Watch RSS for a day after deploy; the old restart policy still applies.

## What a release needs
1. Merge claude/perf-1210 (no calculation change). Build `guru` in `rust:1.97-bookworm` and deploy it as usual.
2. Runtime `.env`: `VAULT_MALLOC_ARENAS=8`. With the server override at cpus 8, the compose line sets `MALLOC_ARENA_MAX` on
   both engines. Without it, the gain is only ~2.5x instead of ~13x on the slow summaries.
3. Re-capture the precomputed summaries as with every deploy. The summary store stamps the binary, so a new binary does not
   serve the old set. The bodies it computes are identical, so the new captures equal the old ones on the same data.
4. After deploy: run `api-fingerprint.py` before and after (expect 0 changed rows), and watch engine RSS against the
   12 GiB limit.
