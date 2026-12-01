import {afterEach, expect, it, vi} from 'vitest';
import {saveSettings} from '../src/services/api';

afterEach(() => vi.unstubAllGlobals());
const res = (status: number, body: unknown = {}) => ({ok: status < 400, status, json: async () => body}) as Response;

it('Q520: a 503 / network failure is retried and the save succeeds', async () => {
  const f = vi.fn().mockResolvedValueOnce(res(503, {error: 'later'})).mockRejectedValueOnce(new TypeError('network')).mockResolvedValueOnce(res(200, {theme: 'aqua'}));
  vi.stubGlobal('fetch', f);
  await expect(saveSettings({theme: 'aqua'}, [1, 1])).resolves.toEqual({theme: 'aqua'});
  expect(f).toHaveBeenCalledTimes(3);
});
it('Q520: a persistent failure rejects so the UI can show it (never silent)', async () => {
  const f = vi.fn().mockResolvedValue(res(500, {error: 'down'}));
  vi.stubGlobal('fetch', f);
  await expect(saveSettings({theme: 'aqua'}, [1, 1])).rejects.toThrow('down');
  expect(f).toHaveBeenCalledTimes(3);
});
it('Q520: a 4xx is final, not retried', async () => {
  const f = vi.fn().mockResolvedValue(res(400, {error: 'bad'}));
  vi.stubGlobal('fetch', f);
  await expect(saveSettings({theme: 'x'}, [1, 1])).rejects.toThrow('bad');
  expect(f).toHaveBeenCalledTimes(1);
});

it('Q520 (K3 review b): a retry of an older save is dropped when a newer save of the same key was issued', async () => {
  const f = vi.fn().mockResolvedValueOnce(res(503, {error: 'later'})).mockResolvedValue(res(200, {}));
  vi.stubGlobal('fetch', f);
  const first = saveSettings({theme: 'A'}, [5]);   // fails once, retry pending
  await new Promise(r => setTimeout(r, 0));
  await saveSettings({theme: 'B'}, [5]);            // newer choice succeeds
  await expect(first).resolves.toEqual({superseded: true});
  const bodies = f.mock.calls.map(c => JSON.parse((c[1] as RequestInit).body as string).theme);
  expect(bodies).toEqual(['A', 'B']);               // A is never re-sent after B
});
