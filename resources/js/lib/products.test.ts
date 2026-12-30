import { describe, expect, test } from 'vite-plus/test';

import {
    describePackedFruit,
    describeProfit,
    describeAging,
    describeRunningOut,
    describeWholesale,
    findProducts,
    formatDaysLeft,
    formatQuantity,
    formatRupiah,
    formatStock,
    formatStockAge,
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

// Numbers keep their unit on the same line with a no-break space, which reads as a space.
const spaced = (text: string) => text.replaceAll('\u00a0', ' ');

describe('formatStockAge', () => {
    test('says how old the oldest stock is and how much of it is left', () => {
        expect(spaced(formatStockAge('berat', { days: 4, quantity: 3_000, is_older: false }))).toBe('4 hari, 3 kg');
        expect(spaced(formatStockAge('paket', { days: 2, quantity: 2, is_older: false }))).toBe('2 hari, 2 paket');
        expect(spaced(formatStockAge('berat', { days: 0, quantity: 500, is_older: false }))).toBe('Hari ini, 0,5 kg');
    });

    test('says when part of the stock is older than every arrival traced', () => {
        expect(spaced(formatStockAge('berat', { days: 12, quantity: 4_000, is_older: true }))).toBe(
            'Lebih dari 12 hari, 4 kg',
        );
        expect(spaced(formatStockAge('berat', { days: 0, quantity: 1_000, is_older: true }))).toBe(
            'Hari ini atau lebih lama, 1 kg',
        );
    });

    test('keeps each number on one line with its unit', () => {
        expect(formatStockAge('berat', { days: 12, quantity: 4_000, is_older: true })).toBe(
            'Lebih dari 12\u00a0hari, 4\u00a0kg',
        );
    });
});

describe('describeAging', () => {
    const pisang = { name: 'Pisang', sell_by: 'berat' as const, shelf_life_days: 4 };

    test('says how much has been in the store how long, against how long it stays fresh', () => {
        expect(spaced(describeAging({ ...pisang, stock_age: { days: 4, quantity: 3_000, is_older: false } }))).toBe(
            'Pisang 3 kg sudah 4 hari di toko, tahan 4 hari',
        );
        expect(spaced(describeAging({ ...pisang, stock_age: { days: 30, quantity: 2_000, is_older: true } }))).toBe(
            'Pisang 2 kg sudah lebih dari 30 hari di toko, tahan 4 hari',
        );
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

describe('findProducts', () => {
    const jeruk = { name: 'Jeruk Medan', code: 12 };
    const parsel = { name: 'Parsel 12', code: null };
    const apel = { name: 'Apel Fuji', code: 1 };
    const products = [apel, jeruk, parsel];

    test('finds names holding the search, whatever its case', () => {
        expect(findProducts(products, '  JERUK ')).toEqual([jeruk]);
        expect(findProducts(products, '')).toEqual(products);
        expect(findProducts(products, 'salak')).toEqual([]);
    });

    test('puts the product with that quick code first, so Enter adds it', () => {
        expect(findProducts(products, '12')).toEqual([jeruk, parsel]);
        expect(findProducts(products, ' 1 ')).toEqual([apel, parsel]);
        expect(findProducts(products, '012')).toEqual([]);
        expect(findProducts([jeruk, parsel], '1')).toEqual([parsel]);
    });

    test('lists a product once when its name holds its own code', () => {
        const rujak = { name: 'Rujak 5', code: 5 };

        expect(findProducts([rujak, jeruk], '5')).toEqual([rujak]);
    });
});
