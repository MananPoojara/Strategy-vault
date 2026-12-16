#!/usr/bin/env node
// Local preview for the #/graph page: serves a built frontend (dist/) plus ONE graph pack from outside the live tree,
// with a stub signed-in account. Never proxies to the live site; binds 127.0.0.1 only.
// usage: node preview-server.mjs DIST_DIR PACK_DIR [PORT] [THEME]
import http from 'node:http';
import {readFile, stat} from 'node:fs/promises';
import {extname, join, normalize, basename} from 'node:path';

const [dist, pack, port = '5199', theme = 'aqua'] = process.argv.slice(2);
if (!dist || !pack) { console.error('usage: preview-server.mjs DIST_DIR PACK_DIR [PORT] [THEME]'); process.exit(2); }
const packId = basename(normalize(pack));
const types = {'.html': 'text/html; charset=utf-8', '.js': 'text/javascript', '.css': 'text/css', '.json': 'application/json', '.svg': 'image/svg+xml',
  '.png': 'image/png', '.jpg': 'image/jpeg', '.woff2': 'font/woff2', '.woff': 'font/woff', '.ttf': 'font/ttf'};
const json = (res, code, body) => { res.writeHead(code, {'content-type': 'application/json'}); res.end(JSON.stringify(body)); };
async function file(res, root, rel) {
  const p = normalize(join(root, rel));
  if (!p.startsWith(normalize(root))) return json(res, 403, {error: 'forbidden'});
  try {
    if (!(await stat(p)).isFile()) throw new Error('not a file');
    res.writeHead(200, {'content-type': types[extname(p)] || 'application/octet-stream', 'cache-control': 'no-store'});
    res.end(await readFile(p));
  } catch { json(res, 404, {error: 'not found'}); }
}
http.createServer(async (req, res) => {
  const url = new URL(req.url, 'http://x'), path = decodeURIComponent(url.pathname);
  if (path === '/api/app/me') return json(res, 200, {user: {id: 'preview', name: 'Preview', email: 'preview@localhost', role: 'viewer'}, settings: {theme}});
  if (path === '/api/app/settings') return json(res, 200, {ok: true});
  if (path === '/api/app/research/me') return json(res, 200, {employee: null, admin: false, ready: true});
  if (path === '/data/kg/CURRENT') { res.writeHead(200, {'content-type': 'text/plain'}); return res.end(packId + '\n'); }
  if (path.startsWith(`/data/kg/${packId}/`)) return file(res, pack, path.slice(`/data/kg/${packId}/`.length));
  if (path.startsWith('/api/') || path.startsWith('/data/')) return json(res, 404, {error: 'not available in the graph preview'});
  if (path === '/' || path === '/index.html') return file(res, dist, 'index.html');
  return file(res, dist, path.slice(1));
}).listen(+port, '127.0.0.1', () => console.log(`graph preview on http://127.0.0.1:${port}/#/graph (pack ${packId}, theme ${theme})`));
