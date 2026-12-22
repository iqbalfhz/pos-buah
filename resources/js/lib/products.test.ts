import { describe, expect, test } from 'vite-plus/test';

import { formatStock, stockValue } from '@/lib/products';

// The same numbers as tests/stock.rs, so the stock count page shows what the server records.
describe('stockValue', () => {
    test('values grams at the cost per kg, minus for missing fruit and plus for extra', () => {
        expect(stockValue({ sell_by: 'berat', avg_cost: 15_000 }, -350)).toBe(-5_250);
        expect(stockValue({ sell_by: 'berat', avg_cost: 30_000 }, 200)).toBe(6_000);
    });

    test('rounds half a rupiah up on both sides of zero', () => {
        expect(stockValue({ sell_by: 'berat', avg_cost: 15_500 }, 1)).toBe(16);
        expect(stockValue({ sell_by: 'berat', avg_cost: 15_500 }, -1)).toBe(-16);
        expect(stockValue({ sell_by: 'berat', avg_cost: 15_499 }, 1)).toBe(15);
    });

    test('values paket by the paket', () => {
        expect(stockValue({ sell_by: 'paket', avg_cost: 100_000 }, -2)).toBe(-200_000);
    });
});

describe('formatStock', () => {
    test('spells out stock below zero', () => {
        expect(formatStock('berat', 1_250)).toBe('1,25 kg');
        expect(formatStock('berat', -350)).toBe('minus 0,35 kg');
        expect(formatStock('paket', -2)).toBe('minus 2 paket');
        expect(formatStock('paket', -1)).toBe('minus 1 paket');
        expect(formatStock('berat', 0)).toBe('0 kg');
    });
});
