// Writes <frontend-data>/library-progress-page.json: library-progress.json with only what the page reads (124 MB -> about 10 MB).
// Run whenever library-progress.json is installed:  node scripts/library-progress-page.mjs <frontend-data dir> [output file]
// The page uses it only while `source_modified` equals the full file's Last-Modified; otherwise it loads the full file.
import {readFileSync, renameSync, statSync, writeFileSync} from 'node:fs';
import {join} from 'node:path';
import {pageSnapshot} from '../src/services/library-progress-page.ts';
const dir = process.argv[2], full = join(dir, 'library-progress.json'), out = process.argv[3] || join(dir, 'library-progress-page.json');
const before = statSync(full).mtimeMs, text = readFileSync(full, 'utf8');
if (statSync(full).mtimeMs !== before) throw Error('library-progress.json changed while it was read; run again.');
const body = JSON.stringify(pageSnapshot(JSON.parse(text), new Date(before).toUTCString()));
writeFileSync(out + '.tmp', body);
renameSync(out + '.tmp', out);
console.log(`library-progress-page.json: ${(body.length / 1e6).toFixed(1)} MB from ${(text.length / 1e6).toFixed(1)} MB`);
