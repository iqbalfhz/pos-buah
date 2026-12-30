import { describe, expect, test } from 'vite-plus/test';

import { refundOf, remainingAfter, subtotalOf } from '@/lib/returns';
import type { ReturnableItem, ReturnReceipt } from '@/types';

const jeruk: ReturnableItem = {
    id: 1,
    product_name: 'Jeruk',
    sell_by: 'berat',
    price: 19_500,
    quantity: 1_250,
    discount: 2_375,
    subtotal: 22_000,
    left: 1_250,
};
const parsel: ReturnableItem = {
    id: 2,
    product_name: 'Parsel',
    sell_by: 'paket',
    price: 100_000,
    quantity: 1,
    discount: 0,
    subtotal: 100_000,
    left: 1,
};

describe('subtotalOf', () => {
    test('takes off the share of the discount the quantity had', () => {
        expect(subtotalOf(jeruk, 1_250)).toBe(22_000);
        expect(subtotalOf(jeruk, 1_000)).toBe(17_600);
        expect(subtotalOf(jeruk, 0)).toBe(0);
    });

    test('drops fractions of a rupiah from the price and from the discount share', () => {
        // 333 g is Rp6.493,5 at Rp19.500/kg, less Rp632,7 of the discount.
        expect(subtotalOf(jeruk, 333)).toBe(5_861);
    });

    test('takes off the share of the potongan as well', () => {
        const withPotongan = { ...jeruk, cart_discount: 2_000, subtotal: 20_000 };

        // 1 kg is Rp19.500, less Rp4.375 of discounts × 1.000 / 1.250.
        expect(subtotalOf(withPotongan, 1_000)).toBe(16_000);
    });
});

describe('refundOf', () => {
    // Rp122.000 of fruit, Rp13.420 tax, and Rp135.420 rounds to Rp135.500.
    const sale = { tax_percent: 11, remaining_total: 135_500 };

    test('bills what is left again and gives back what the total drops by', () => {
        // Rp117.600 left, plus Rp12.936 tax, and Rp130.536 rounds to Rp130.500...
        expect(refundOf([jeruk, parsel], { 1: 250 }, sale)).toEqual({ refund: 5_000, remaining: 130_500 });
    });

    test('drops fractions of a rupiah from the tax before rounding', () => {
        // Rp115.541 left, plus Rp12.709,51 tax, and Rp128.250 rounds down to Rp128.000.
        expect(refundOf([jeruk, parsel], { 1: 367 }, sale)).toEqual({ refund: 7_500, remaining: 128_000 });
    });

    test('gives back nothing when a late receipt left less than what is still on it', () => {
        const lowered = { tax_percent: 11, remaining_total: 100_000 };

        expect(refundOf([jeruk, parsel], {}, lowered)).toEqual({ refund: 0, remaining: 100_000 });
    });

    test('gives back all that is left when everything comes back', () => {
        expect(refundOf([jeruk, parsel], { 1: 1_250, 2: 1 }, sale)).toEqual({ refund: 135_500, remaining: 0 });
    });

    test('counts only what is still on the receipt', () => {
        const afterEarlier = { tax_percent: 11, remaining_total: 130_500 };
        const leftOfJeruk = { ...jeruk, left: 1_000 };

        expect(refundOf([leftOfJeruk, parsel], { 1: 5_000 }, afterEarlier)).toEqual({
            refund: 19_500,
            remaining: 111_000,
        });
        expect(refundOf([leftOfJeruk, parsel], {}, afterEarlier)).toEqual({ refund: 0, remaining: 130_500 });
    });
});

describe('remainingAfter', () => {
    const returned = (id: number, refund: number): ReturnReceipt => ({
        id,
        sale_id: 1,
        user_id: 1,
        shift_id: null,
        refund,
        tax: 0,
        reason: 'Rusak',
        created_at: '2026-12-28T03:00:00Z',
        items: [],
    });

    test('takes each return off the total, up to the one asked for', () => {
        const returns = [returned(4, 5_000), returned(9, 30_500)];

        expect(remainingAfter(135_500, returns, 4)).toBe(130_500);
        expect(remainingAfter(135_500, returns, 9)).toBe(100_000);
    });
});
