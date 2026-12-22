import { describe, expect, test } from 'vite-plus/test';

import { salesOf } from '@/lib/reports';

describe('salesOf', () => {
    test('counts new bon as sales but not bon paid off', () => {
        const payments = { cash: 50_000, qris: 20_000, transfer: 0, bon: 39_000, bon_paid: 15_000 };

        expect(salesOf(payments)).toBe(35_000 + 20_000 + 39_000);
    });
});
