import {describe, expect, it} from 'vitest';
import {basketPositions} from '../src/services/stock-selection';

describe('basket positions', () => {
  it('holds 40 for the ranked 20 long + 20 short card and leaves other cards alone', () => {
    expect(basketPositions('schmacd_rank', '10')).toBe('40');
    expect(basketPositions('lkqts_macs', '10')).toBe('10');
  });
});
