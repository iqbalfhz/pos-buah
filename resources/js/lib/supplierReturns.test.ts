import { describe, expect, test } from 'vite-plus/test';

import { describeRefund, priceOfReturning } from '@/lib/supplierReturns';

describe('priceOfReturning', () => {
    const entry = { quantity: 3, cost: 200_000 };
    const nothing = { quantity: 0, cost: 0 };

    test('takes the price per paket or kg, rounded to the rupiah', () => {
        expect(priceOfReturning(entry, 1, nothing)).toBe(66_667);
        expect(priceOfReturning({ quantity: 10_000, cost: 200_000 }, 2_000, nothing)).toBe(40_000);
    });

    test('lets the last of it take what is left of the price', () => {
        expect(priceOfReturning(entry, 1, { quantity: 2, cost: 133_334 })).toBe(66_666);
        expect(priceOfReturning(entry, 3, nothing)).toBe(200_000);
    });
});

describe('describeRefund', () => {
    test('says where the money went', () => {
        expect(describeRefund({ on_credit: true, shift_id: null })).toBe('Potong utang');
        expect(describeRefund({ on_credit: false, shift_id: 4 })).toBe('Uang masuk laci');
        expect(describeRefund({ on_credit: false, shift_id: null })).toBe('Uang di luar laci');
    });
});
