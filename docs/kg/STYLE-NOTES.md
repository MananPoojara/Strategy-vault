# Graph page style notes (2 Dec 2026)

Design principles for the redesigned Knowledge Graph page (`#/graph`).

The reference for the intended feel was a public knowledge-map site with a 3D "universe" mode. It was studied in headless Chromium (desktop 1440×900 and phone 390×844; initial view, hover, click/focus, fly-to frames, zoom, path finding, phone tap). Screenshots are kept outside Git:

`/home/server/.cache/strategy-vault-webapp/claude-continuation-20261020/deliverables-staging/graph-style/reference/`

| File | What it shows |
|---|---|
| `01-initial.png`, `10-whole-map.png` | the default tree view, then the whole-map overview |
| `11-3d-initial.png`, `12-3d-idle-*.png` | 3D universe on load; idle frames (slow drift) |
| `13-3d-hover.png` | hover: everything dims, a small card names the point |
| `14-3d-flyto-*.png`, `15-3d-focus.png` | click: camera glides to the point, side panel opens, its links stay lit |
| `16-3d-zoom-in.png` | zoomed in: labels appear only near the camera |
| `20b-path-suggest.png`, `21-path-*.png`, `22-path-3d-*.png` | path finding: two pickers, hop list, the route drawn as one bright line |
| `08-phone.png`, `17-phone-3d.png`, `18-phone-3d-tap.png` | phone: the panel becomes a bottom sheet |

Only principles were taken from it. The colours, branding, layout, text and code are not used. The redesigned page uses Strategy Vault's own theme tokens and components.

## Principles

1. **One stage, one idea.** The first screen is a single living picture: the whole vault as a universe. Every other view (2D Explorer, Concept Diff) is one click away but never competes with the first impression.
2. **Light lives in the points, not the chrome.** Nodes are soft, additive glows on a deep canvas. Chrome around the canvas stays quiet: thin borders, small type and no heavy panels over the picture.
3. **Size means something.** A point's size is its weight in the vault: strategies for a guru or book, links for a hub, zero-cost runs for a strategy. The eye finds the big systems first, so the legend can stay short.
4. **Structure reads as galaxies around a core.** Author galaxies sit on an outer shell. The shared vocabulary (indicators, concepts, styles) forms a bright core. Faint aggregate threads show which galaxies lean on which hubs. Individual edges stay hidden until asked for.
5. **Never draw everything.** Edges appear only for what the user is looking at: the hovered or focused neighbourhood, or a path. The full edge set is never drawn, which keeps the picture calm and the frame rate high.
6. **Hover is a question; the answer is contrast.** On hover, the node's links light up as paths to its neighbours and everything else dims. A one-line tooltip gives name, kind and one key number. Nothing else moves.
7. **Click is a commitment.** A click glides the camera to the node (eased, about a second), keeps its paths lit and opens a small card. The card has 3–4 numbers, one link to the full page and nothing else by default.
8. **Labels on demand.** At rest only a handful of the largest names are labelled. Hovered, focused and path nodes gain labels. Labels fade with depth so the scene never turns into text soup.
9. **Motion is slow and optional.** An idle scene drifts and rotates very slowly, so it feels alive without demanding attention. Any interaction stops the drift. Reduced-motion users get a still scene and instant transitions.
10. **A path is a story.** Picking two nodes draws one glowing trail through the universe, with light flowing along it. Beside it, a short list of hop cards says why each step connects ("uses indicator", with the rule line as receipt).
11. **Few controls, all reversible.** Search, one lens switch, market, "Find a path" and reset. Every control works by touch, mouse and keyboard, and Escape always steps back.
12. **Lenses recolour; they do not rebuild.** Switching a lens (CAGR, Sharpe, Max DD, Win rate, Significant %) morphs colour and glow in place over about 400 ms. The layout never jumps, so the user keeps their bearings.
13. **The canvas has its own night.** The universe draws on its own deep canvas in every site theme. The accents come from the active theme, so it still looks like Strategy Vault in a light theme.
14. **Phones get the same universe.** Tap acts as hover and focus together, a pinch zooms and one finger orbits. The card becomes a bottom sheet that never covers the whole scene.
15. **Numbers stay honest.** The tooltip and the card use the vault's own vocabulary: "X/Y significant", medians from zero-cost runs, and "best" labelled as a single, optimistic run. Simulated results are never presented as book figures.
