import { expect, test } from 'vite-plus/test';

import { formatDebtLimit } from '@/lib/customers';

test('an empty limit and a zero limit read differently', () => {
    expect(formatDebtLimit(null)).toBe('Tanpa batas');
    expect(formatDebtLimit(0)).toBe('Tidak boleh bon');
    expect(formatDebtLimit(500_000)).toBe('Rp500.000');
});
