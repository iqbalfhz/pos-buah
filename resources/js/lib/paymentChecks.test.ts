import { describe, expect, test } from 'vite-plus/test';

import { checkTotals, describeUncheckedDay } from '@/lib/paymentChecks';
import type { BankPayment } from '@/types';

function payment(overrides: Partial<BankPayment>): BankPayment {
    return {
        kind: 'sale',
        id: 1,
        paid_at: '2026-12-21T01:00:00Z',
        method: 'qris',
        amount: 10_000,
        description: 'Struk S-1',
        href: '/sales/1',
        check: null,
        is_before_checks: false,
        ...overrides,
    };
}

const CHECK = { id: 1, checked_by: 'Iqbal', checked_at: '2026-12-22T01:00:00Z' };

describe('checking QRIS and transfers', () => {
    test('adds up each method, and counts only what waits for a tick', () => {
        const payments = [
            payment({ amount: 75_000, check: CHECK }),
            payment({ method: 'transfer', amount: 25_000 }),
            payment({ amount: 20_000 }),
            payment({ method: 'transfer', amount: 5_000, is_before_checks: true }),
        ];

        expect(checkTotals(payments)).toEqual({ qris: 95_000, transfer: 30_000, checked: 1, toCheck: 3 });
        expect(checkTotals([])).toEqual({ qris: 0, transfer: 0, checked: 0, toCheck: 0 });
    });

    test('says which day still waits, and for how much', () => {
        expect(describeUncheckedDay({ date: '2026-12-21', count: 4, amount: 95_000 })).toBe(
            'QRIS dan transfer 21 Des 2026 belum dicek: 4 pembayaran, Rp95.000',
        );
    });
});
