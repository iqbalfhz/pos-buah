import { expect, test } from 'vite-plus/test';

import { bonRoom, formatDebtLimit } from '@/lib/customers';

test('an empty limit and a zero limit read differently', () => {
    expect(formatDebtLimit(null)).toBe('Tanpa batas');
    expect(formatDebtLimit(0)).toBe('Tidak boleh bon');
    expect(formatDebtLimit(500_000)).toBe('Rp500.000');
});

test('the room left for bon is the limit minus what is owed', () => {
    const siti = { id: 1, name: 'Bu Siti', debt: 200_000, debt_limit: 500_000 };

    expect(bonRoom(siti)).toBe(300_000);
    // A lowered limit leaves no room rather than a negative one.
    expect(bonRoom({ ...siti, debt_limit: 150_000 })).toBe(0);
    expect(bonRoom({ ...siti, debt_limit: null })).toBeNull();
});
