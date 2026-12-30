import { describe, expect, test } from 'vite-plus/test';

import { advanceToDeduct } from '@/lib/payrolls';

describe('advanceToDeduct', () => {
    test('takes the whole kasbon when the wages cover it', () => {
        expect(advanceToDeduct(30_000, 60_000)).toBe(30_000);
    });

    test('takes no more than the wages, so the rest waits for the next payment', () => {
        expect(advanceToDeduct(80_000, 60_000)).toBe(60_000);
    });

    test('takes nothing when nothing is owed or nothing is left of the wages', () => {
        expect(advanceToDeduct(0, 60_000)).toBe(0);
        expect(advanceToDeduct(30_000, -5_000)).toBe(0);
    });
});
