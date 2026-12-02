#!/usr/bin/env node
// Real-browser check of #/graph against preview-server.mjs: lazy-loading network proof, screenshots (light + dark, desktop + phone),
// console errors and frame rate. usage: PW_DIR=<dir containing node_modules/playwright> node browser-check.mjs BASE_URL OUT_DIR
import {createRequire} from 'node:module';
import {mkdir, writeFile} from 'node:fs/promises';
const require = createRequire((process.env.PW_DIR || process.cwd()) + '/');
const {chromium} = require('playwright');
const [base = 'http://127.0.0.1:5199', out = './kg-shots'] = process.argv.slice(2);
await mkdir(out, {recursive: true});
const browser = await chromium.launch({executablePath: process.env.PW_CHROME || undefined, args: ['--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist']});
const report = {base, network: {}, fps: {}, consoleErrors: [], screenshots: []};
const tag = u => (/GraphPage-[^/]*\.js/.test(u) ? 'GraphPage chunk' : /Cosmos-[^/]*\.js/.test(u) ? 'Cosmos chunk' : /three-0\.149/.test(u) ? 'three.js'
  : /\/data\/kg\/CURRENT/.test(u) ? 'kg CURRENT' : /ui\/graph\.json/.test(u) ? 'ui/graph.json' : /ui\/detail\//.test(u) ? 'ui/detail shard' : null);

async function page(theme, viewport = {width: 1440, height: 900}) {
  const ctx = await browser.newContext({viewport, deviceScaleFactor: 1, reducedMotion: 'no-preference'});
  const p = await ctx.newPage(), reqs = [];
  p.on('request', r => { const t = tag(r.url()); if (t) reqs.push(t); });
  p.on('console', m => { if (m.type() === 'error') report.consoleErrors.push(`[${theme} ${viewport.width}] ${m.text()}`); });
  p.on('pageerror', e => report.consoleErrors.push(`[${theme} ${viewport.width}] pageerror ${e.message}`));
  return {ctx, p, reqs};
}
const shot = async (p, name) => { const f = `${out}/${name}.png`; await p.screenshot({path: f}); report.screenshots.push(f); };
const setTheme = async (p, theme) => { await p.click(`.themes button[data-theme="${theme}"]`); await p.waitForTimeout(300); };
// frame rate while dragging the 2D canvas (the Explorer redraws only on change, so an idle rAF count would be meaningless)
const panFps = async p => {
  const box = await p.locator('.kg-explorer .kg-canvas').boundingBox();
  const cx = box.x + box.width / 2, cy = box.y + box.height / 2;
  await p.mouse.move(cx, cy); await p.mouse.down();
  const fps = fpsOf(p);
  for (let i = 0; i < 60; i++) { await p.mouse.move(cx + 200 * Math.sin(i / 6), cy + 120 * Math.cos(i / 6)); await p.waitForTimeout(40); }
  await p.mouse.up();
  return fps;
};
const fpsOf = p => p.evaluate(() => new Promise(ok => { let n = 0; const t0 = performance.now(); const f = () => { n++; if (performance.now() - t0 < 3000) requestAnimationFrame(f); else ok(Math.round(n / ((performance.now() - t0) / 1000))); }; requestAnimationFrame(f); }));

// ---- 1. lazy-loading proof: nothing graph-related before #/graph; three.js only when Cosmos opens
{
  const {ctx, p, reqs} = await page('aqua');
  await p.goto(`${base}/#/research`); await p.waitForLoadState('networkidle');
  report.network.beforeGraph = [...reqs];
  await p.evaluate(() => { location.hash = '#/graph?tab=explorer'; });
  await p.waitForSelector('.kg-explorer canvas'); await p.waitForLoadState('networkidle');
  report.network.afterExplorer = [...reqs];
  await p.click('role=tab[name="3D Cosmos"]');
  await p.waitForSelector('.kg-cosmos canvas'); await p.waitForLoadState('networkidle');
  report.network.afterCosmos = [...reqs];
  await p.waitForTimeout(3500);
  report.fps.cosmos = await fpsOf(p);
  report.fps.cosmosEngine = await p.$eval('.kg-fps', e => +e.dataset.fps);
  await p.click('role=button[name="Sharpe"]'); await p.waitForTimeout(100);
  report.fps.cosmosDuringLens = await fpsOf(p);
  await ctx.close();
}
// ---- 2. screenshots per sub-tab, light (aqua) and dark (midnight)
for (const theme of ['aqua', 'midnight']) {
  const {ctx, p} = await page(theme);
  await p.goto(`${base}/#/graph?tab=explorer`); await p.waitForSelector('.kg-explorer canvas');
  await setTheme(p, theme); await p.waitForTimeout(800);
  await shot(p, `${theme}-explorer`);
  report.fps[`explorer-${theme}-panning`] = await panFps(p);
  await p.evaluate(() => { location.hash = '#/graph?tab=explorer&focus=guru%3Aconnors&lens=sharpe&market=india'; }); await p.waitForTimeout(1400);
  await shot(p, `${theme}-explorer-focus-connors-sharpe-india`);
  await p.evaluate(() => { location.hash = '#/graph?focus=strategy%3Arsi2_5d'; }); await p.waitForSelector('.kg-cosmos canvas'); await p.waitForTimeout(3000);
  await shot(p, `${theme}-cosmos-focus-strategy-drawer`);
  await p.evaluate(() => { location.hash = '#/graph?lens=cagr'; }); await p.waitForTimeout(2500);
  await shot(p, `${theme}-cosmos-cagr-lens`);
  if (theme === 'aqua') { await p.check('text=Dark space'); await p.waitForTimeout(1200); await shot(p, 'aqua-cosmos-dark-space'); await p.uncheck('text=Dark space'); }
  await p.evaluate(() => { location.hash = '#/graph?tab=path&from=guru%3Aconnors&to=guru%3Alwilliams'; }); await p.waitForSelector('.kg-hops'); await p.waitForTimeout(1200);
  await shot(p, `${theme}-path`);
  await p.evaluate(() => { location.hash = '#/graph?tab=diff&focus=primitive%3Arsi'; }); await p.waitForSelector('.kg-diff-t'); await p.click('.kg-diff-t tbody tr:first-child button[aria-expanded]');
  await p.waitForSelector('.kg-receipts blockquote'); await shot(p, `${theme}-concept-diff`);
  await p.evaluate(() => { location.hash = '#/graph?from=guru%3Aconnors&to=guru%3Alwilliams&fly=1'; }); await p.waitForSelector('.kg-cosmos canvas'); await p.waitForTimeout(2500);
  await shot(p, `${theme}-cosmos-path-flythrough`);
  await ctx.close();
}
// ---- 3. phone width
{
  const {ctx, p} = await page('aqua-phone', {width: 390, height: 844});
  for (const [name, hash] of [['explorer', 'tab=explorer'], ['drawer', 'tab=explorer&focus=book%3Astc9'], ['path', 'tab=path&from=guru%3Aconnors&to=primitive%3Abollinger'], ['diff', 'tab=diff']]) {
    await p.goto(`${base}/#/graph?${hash}`); await p.waitForTimeout(2200);
    const overflow = await p.evaluate(() => document.documentElement.scrollWidth - innerWidth);
    report[`phoneOverflow_${name}`] = overflow;
    await p.screenshot({path: `${out}/phone-${name}.png`, fullPage: true}); report.screenshots.push(`${out}/phone-${name}.png`);
  }
  await ctx.close();
}
await browser.close();
await writeFile(`${out}/browser-report.json`, JSON.stringify(report, null, 1));
console.log(JSON.stringify({network: report.network, fps: report.fps, consoleErrors: report.consoleErrors, phone: Object.fromEntries(Object.entries(report).filter(([k]) => k.startsWith('phone')))}, null, 1));
