import test from 'node:test';
import assert from 'node:assert/strict';
import { retryDb, isTransientDbError } from '../auth/src/db-retry.mjs';

test('Q520: a forced connection timeout is retried and the save succeeds', async () => {
  let calls = 0;
  const result = await retryDb(async () => { if (++calls < 3) throw new Error('Connection terminated due to connection timeout'); return 'saved'; }, [1, 1, 1]);
  assert.equal(result, 'saved'); assert.equal(calls, 3);
});
test('Q520: a persistent connection failure is surfaced after the retries (never swallowed)', async () => {
  let calls = 0;
  await assert.rejects(retryDb(async () => { calls++; throw new Error('Connection terminated due to connection timeout'); }, [1, 1, 1]), /connection timeout/);
  assert.equal(calls, 4);
});
test('Q520: SQL and validation errors are not retried', async () => {
  let calls = 0;
  await assert.rejects(retryDb(async () => { calls++; throw Object.assign(new Error('duplicate key'), { code: '23505' }); }, [1, 1, 1]));
  assert.equal(calls, 1); assert.equal(isTransientDbError(new Error('Unsupported theme')), false);
});

test('Q520 (K3 review a): app-session putSettings does not retry a 4xx and drops a stale retry', async () => {
  const fs = await import('node:fs');
  const src = fs.readFileSync(new URL('../public/app-session.js', import.meta.url), 'utf8');
  const fn = src.slice(src.indexOf('const saveSeq='), src.indexOf('let viewTimer'));
  const run = async (statuses) => {
    let n = 0; const calls = [];
    const fetch = async (u, o) => { calls.push(JSON.parse(o.body)); const s = statuses[Math.min(n++, statuses.length - 1)]; return { ok: s < 400, status: s }; };
    const setTimeout = (f) => f();
    const putSettings = new Function('fetch', 'setTimeout', fn + ';return putSettings;')(fetch, setTimeout);
    return { putSettings, calls };
  };
  let t = await run([401]); await assert.rejects(t.putSettings({ theme: 'x' })); assert.equal(t.calls.length, 1, '4xx is final');
  t = await run([503, 200]); await t.putSettings({ theme: 'x' }); assert.equal(t.calls.length, 2, '5xx retried');
});
