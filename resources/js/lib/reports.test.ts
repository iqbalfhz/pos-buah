import { describe, expect, test } from 'vite-plus/test';

import { describeLine, salesOf } from '@/lib/reports';
import type { StockLine } from '@/types';

describe('salesOf', () => {
    test('counts new bon as sales but not bon paid off', () => {
        const payments = { cash: 50_000, qris: 20_000, transfer: 0, bon: 39_000, bon_paid: 15_000 };

        expect(salesOf(payments)).toBe(35_000 + 20_000 + 39_000);
    });
});

describe('describeLine', () => {
    const line = (fields: Partial<StockLine>): StockLine => ({
        kind: 'terjual',
        quantity: -1_000,
        balance: 9_000,
        first_at: '2026-12-22T03:00:00Z',
        last_at: '2026-12-22T03:00:00Z',
        transactions: null,
        supplier_name: null,
        note: null,
        user_name: null,
        ...fields,
    });

    test('names the supplier, the note, and who recorded it', () => {
        expect(describeLine(line({ kind: 'masuk', supplier_name: 'Bu Ani', user_name: 'Iqbal' }))).toBe(
            'dari Bu Ani · oleh Iqbal',
        );
        expect(describeLine(line({ kind: 'terbuang', note: 'busuk', user_name: 'Iqbal' }))).toBe('busuk · oleh Iqbal');
    });

    test('counts the transactions added up in a line', () => {
        expect(describeLine(line({ transactions: 38, user_name: 'Rina' }))).toBe('38 transaksi · oleh Rina');
        expect(describeLine(line({ kind: 'batal', transactions: 2 }))).toBe('2 transaksi');
    });

    test('is empty when there is nothing to tell', () => {
        expect(describeLine(line({ kind: 'packing' }))).toBe('');
    });
});
