// Writes the pages' short copies <frontend-data>/library-progress-page.json and research-share-library-page.json (services/page-copies).
// Run whenever one of the full files is installed:  node scripts/library-progress-page.mjs <frontend-data dir> [output dir]
// The page uses a copy only while its `source_modified` equals the full file's Last-Modified; otherwise it loads the full file.
import {readFileSync, renameSync, statSync, writeFileSync} from 'node:fs';
import {join} from 'node:path';
import {pageShareLibrary, pageSnapshot} from '../src/services/page-copies.ts';
const dir = process.argv[2], to = process.argv[3] || dir;
for (const [name, shorten] of [['library-progress', (text, modified) => pageSnapshot(JSON.parse(text), modified)], ['research-share-library', pageShareLibrary]]) {
  const full = join(dir, name + '.json'), out = join(to, name + '-page.json');
  const before = statSync(full).mtimeMs, text = readFileSync(full, 'utf8');
  if (statSync(full).mtimeMs !== before) throw Error(`${name}.json changed while it was read; run again.`);
  const body = JSON.stringify(shorten(text, new Date(before).toUTCString()));
  writeFileSync(out + '.tmp', body);
  renameSync(out + '.tmp', out);
  console.log(`${name}-page.json: ${(body.length / 1e6).toFixed(1)} MB from ${(text.length / 1e6).toFixed(1)} MB`);
}
