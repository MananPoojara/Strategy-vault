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
