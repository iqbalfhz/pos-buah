import { describe, expect, test } from 'vite-plus/test';

import {
    cashCount,
    cashCountLines,
    cashTotal,
    describeCashDifference,
    drawerLines,
    formatStoreClock,
    formatStoreTime,
    formatStoreTimes,
} from '@/lib/shifts';
import type { ShiftDrawer, ShiftSales } from '@/types';

describe('formatStoreTimes', () => {
    test('shows one time for changes in the same minute', () => {
        expect(formatStoreTimes('2026-12-22T09:56:05Z', '2026-12-22T09:56:48Z')).toBe(
            formatStoreTime('2026-12-22T09:56:05Z'),
        );
    });

    test('ends a longer range with the clock only', () => {
        expect(formatStoreTimes('2026-12-22T03:02:00Z', '2026-12-22T09:45:00Z')).toBe(
            `${formatStoreTime('2026-12-22T03:02:00Z')}–${formatStoreClock('2026-12-22T09:45:00Z')}`,
        );
    });
});

describe('shift receipts', () => {
    const sales: ShiftSales = {
        transactions: 5,
        cash: 70_000,
        qris: 75_000,
        transfer: 40_000,
        bon: 20_000,
        voids: 0,
        voided: 0,
        returns: 0,
        refunded: 0,
    };
    const quietDrawer: ShiftDrawer = {
        debt_payments: 0,
        deposits: 0,
        refunded_by_suppliers: 0,
        cash_taken_out: 0,
        paid_to_suppliers: 0,
        refunded_deposits: 0,
        refunded_returns: 0,
        advances: 0,
        expected_cash: 170_000,
        cash_difference: 0,
    };

    test('list the opening cash and cash sales, then only money that moved', () => {
        expect(drawerLines(100_000, sales, quietDrawer)).toEqual([
            { label: 'Uang awal', amount: 100_000 },
            { label: 'Penjualan tunai', amount: 70_000 },
        ]);

        const busy = {
            ...quietDrawer,
            debt_payments: 10_000,
            deposits: 30_000,
            refunded_by_suppliers: 20_000,
            cash_taken_out: 5_000,
            paid_to_suppliers: 60_000,
            refunded_deposits: 25_000,
            refunded_returns: 10_000,
            advances: 15_000,
        };
        expect(drawerLines(0, { ...sales, cash: 0 }, busy)).toEqual([
            { label: 'Uang awal', amount: 0 },
            { label: 'Penjualan tunai', amount: 0 },
            { label: 'Pelunasan bon', amount: 10_000 },
            { label: 'DP pesanan', amount: 30_000 },
            { label: 'Retur pemasok', amount: 20_000 },
            { label: 'Kas keluar', amount: -5_000 },
            { label: 'Bayar pemasok', amount: -60_000 },
            { label: 'DP dikembalikan', amount: -25_000 },
            { label: 'Uang retur', amount: -10_000 },
            { label: 'Kasbon', amount: -15_000 },
        ]);
    });

    test('say how the drawer came out', () => {
        expect(describeCashDifference(null)).toBe('Belum dihitung');
        expect(describeCashDifference(0)).toBe('Pas');
        expect(describeCashDifference(-2_000)).toBe('Kurang Rp2.000');
        expect(describeCashDifference(500)).toBe('Lebih Rp500');
    });
});

describe('counting the drawer', () => {
    test('every note and coin goes to the server, an empty field as none', () => {
        const count = cashCount({ 100_000: '5', 20_000: '2', 500: '' });

        expect(Object.keys(count)).toHaveLength(10);
        expect(count).toMatchObject({ 100_000: 5, 20_000: 2, 500: 0, 100: 0 });
        expect(cashTotal(count)).toBe(540_000);
    });

    test('the count prints the biggest notes first, without the ones the drawer had none of', () => {
        expect(cashCountLines({ '500': 3, '100000': 2, '2000': 0 })).toEqual([
            { label: '2 × Rp100.000', amount: 200_000 },
            { label: '3 × Rp500', amount: 1_500 },
        ]);
    });
});
