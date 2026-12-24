// Writes <frontend-data>/futures-markets.json ({variant id: [futures markets with a measured result]}) from library-progress.json.
// Run after every release that installs a new library-progress.json:  node scripts/futures-markets.mjs <frontend-data dir> [output file]
import {readFileSync, renameSync, writeFileSync} from 'node:fs';
import {join} from 'node:path';
const dir = process.argv[2], out = process.argv[3] || join(dir, 'futures-markets.json'), markets = {};
for (const row of JSON.parse(readFileSync(join(dir, 'library-progress.json'), 'utf8')).measured_backtests)
  if (row.result_status === 'available' && /\(Norgate &[^)]+\)$/.test(row.instrument)) (markets[row.variant_id] ||= new Set()).add(row.instrument);
const ids = Object.keys(markets).sort();
if (!ids.length) throw Error('No futures results found: the existing file is left as it is.');
writeFileSync(out + '.tmp', JSON.stringify(Object.fromEntries(ids.map(id => [id, [...markets[id]].sort()]))));
renameSync(out + '.tmp', out);
console.log(`futures-markets.json: ${ids.length} rule variants, ${new Set(ids.flatMap(id => [...markets[id]])).size} markets`);
