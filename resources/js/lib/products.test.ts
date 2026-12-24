import { describe, expect, test } from 'vite-plus/test';

import {
    describePackedFruit,
    describeProfit,
    describeRunningOut,
    describeWholesale,
    formatDaysLeft,
    formatQuantity,
    formatRupiah,
    formatStock,
    stockValue,
} from '@/lib/products';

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

describe('formatQuantity', () => {
    test('writes minus with the same sign as rupiah', () => {
        expect(formatQuantity('berat', 1_250)).toBe('1,25 kg');
        expect(formatQuantity('berat', -500)).toBe('−0,5 kg');
        expect(formatQuantity('paket', -2)).toBe('−2 paket');
        expect(formatRupiah(-2_000)).toBe('−Rp2.000');
    });
});

describe('describePackedFruit', () => {
    test('lists each fruit with the grams it gave, which are stored as minus', () => {
        const fruit = (product_name: string, quantity: number) => ({
            product_name,
            sell_by: 'berat' as const,
            quantity,
            cost: -quantity * 20,
        });

        expect(describePackedFruit([fruit('Jeruk', -3_000), fruit('Apel', -1_500)])).toBe('Jeruk 3 kg, Apel 1,5 kg');
        expect(describePackedFruit([])).toBe('');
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

describe('formatDaysLeft', () => {
    test('reads as a rough number of whole days', () => {
        expect(formatDaysLeft(8_600, 17)).toBe('±17 hari');
        expect(formatDaysLeft(1, 1)).toBe('±1 hari');
    });

    test('says when stock runs out today or is already gone', () => {
        expect(formatDaysLeft(200, 0)).toBe('Kurang dari 1 hari');
        expect(formatDaysLeft(0, 0)).toBe('Habis');
    });
});

describe('describeRunningOut', () => {
    const anggur = { name: 'Anggur', sell_by: 'berat' as const, stock: 500 };

    test('says what is left and how long it lasts', () => {
        expect(describeRunningOut({ ...anggur, days_left: 1 })).toBe(
            'Stok Anggur tinggal 0,5 kg, cukup sekitar 1 hari',
        );
        expect(describeRunningOut({ ...anggur, days_left: 0 })).toBe(
            'Stok Anggur tinggal 0,5 kg, cukup kurang dari sehari',
        );
    });

    test('says when nothing is left', () => {
        expect(describeRunningOut({ ...anggur, stock: 0, days_left: 0 })).toBe('Stok Anggur habis');
    });
});

describe('describeProfit', () => {
    test('says what a price leaves over cost, as a share of the cost', () => {
        expect(describeProfit(19_500, 15_000, 'kg')).toEqual({ text: 'Untung Rp4.500/kg (30%)', isLoss: false });
        expect(describeProfit(275_000, 190_000, 'paket')).toEqual({
            text: 'Untung Rp85.000/paket (45%)',
            isLoss: false,
        });
    });

    test('marks a price below cost as a loss', () => {
        expect(describeProfit(14_500, 15_000, 'kg')).toEqual({ text: 'Rugi Rp500/kg (3%)', isLoss: true });
    });

    test('says when a price only covers its cost', () => {
        expect(describeProfit(15_000, 15_000, 'kg')).toEqual({ text: 'Sama dengan modal', isLoss: false });
    });

    test('says nothing without a cost or a price to compare', () => {
        expect(describeProfit(19_500, 0, 'kg')).toBeNull();
        expect(describeProfit(Number.NaN, 15_000, 'kg')).toBeNull();
        expect(describeProfit(0, 15_000, 'kg')).toBeNull();
    });
});

describe('describeWholesale', () => {
    test('gives the price per kg and the weight it starts at', () => {
        expect(describeWholesale(28_000, 5_000)).toBe('Rp28.000/kg mulai 5 kg');
        expect(describeWholesale(28_000, 2_500)).toBe('Rp28.000/kg mulai 2,5 kg');
    });

    test('says when fruit is not sold wholesale', () => {
        expect(describeWholesale(null, null)).toBe('Tidak ada');
    });
});
