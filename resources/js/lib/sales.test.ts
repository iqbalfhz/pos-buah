import { describe, expect, test } from 'vite-plus/test';

import { formatItemPrice, paymentLabel, paymentParts, refundMethod } from '@/lib/sales';
import type { ReceiptSale, SaleItem } from '@/types';

test('formatItemPrice says when a line went at obral', () => {
    const item: SaleItem = {
        id: 1,
        product_name: 'Mangga',
        sell_by: 'berat',
        price: 16_000,
        quantity: 1_500,
        discount: 0,
        subtotal: 24_000,
        is_markdown: false,
    };

    expect(formatItemPrice(item)).toBe('1,5 kg × Rp16.000');
    expect(formatItemPrice({ ...item, is_markdown: true })).toBe('1,5 kg × Rp16.000 (obral)');
});

describe('a split payment', () => {
    const sale: ReceiptSale = {
        number: '21-12-26-0001',
        tax_percent: 0,
        tax: 0,
        total: 75_000,
        payment_method: 'qris',
        paid_amount: 75_000,
        change_amount: 0,
        created_at: '2026-12-21T03:00:00Z',
    };

    test('is paid one way without a cash part', () => {
        expect(paymentParts(sale)).toEqual([{ method: 'qris', amount: 75_000 }]);
        expect(paymentLabel(sale)).toBe('QRIS');
    });

    test('takes cash first and the rest by QRIS or transfer', () => {
        const split = { ...sale, cash_part: 50_000 };

        expect(paymentParts(split)).toEqual([
            { method: 'cash', amount: 50_000 },
            { method: 'qris', amount: 25_000 },
        ]);
        expect(paymentLabel(split)).toBe('Tunai + QRIS');
    });

    test('is paid back in cash, while other sales pay back their own way', () => {
        expect(refundMethod({ ...sale, cash_part: 50_000 })).toBe('cash');
        expect(refundMethod(sale)).toBe('qris');
    });
});
