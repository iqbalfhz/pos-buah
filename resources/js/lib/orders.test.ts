import { describe, expect, test } from 'vite-plus/test';

import { cartOf, describeDueOrder, itemsTotal, pickupTiming } from '@/lib/orders';
import type { CashierProduct, OrderItem } from '@/types';

describe('pickupTiming', () => {
    test('names today and tomorrow, and how late a pickup is', () => {
        expect(pickupTiming('2026-12-24', '2026-12-24')).toEqual({ label: 'Hari ini', isLate: false });
        expect(pickupTiming('2026-12-25', '2026-12-24')).toEqual({ label: 'Besok', isLate: false });
        expect(pickupTiming('2026-12-21', '2026-12-24')).toEqual({ label: 'Lewat 3 hari', isLate: true });
    });

    test('says nothing about later days, which show their date', () => {
        expect(pickupTiming('2026-12-26', '2026-12-24')).toBeNull();
    });

    test('counts days across the end of a month', () => {
        expect(pickupTiming('2027-01-01', '2026-12-31')).toEqual({ label: 'Besok', isLate: false });
    });
});

describe('describeDueOrder', () => {
    test('says when an order is picked up today, or how late it is', () => {
        expect(describeDueOrder('Bu Sari', '2026-12-24', '2026-12-24')).toBe('Pesanan Bu Sari diambil hari ini');
        expect(describeDueOrder('Bu Sari', '2026-12-22', '2026-12-24')).toBe(
            'Pesanan Bu Sari lewat 2 hari, belum diambil',
        );
    });
});

describe('cartOf', () => {
    const jeruk: CashierProduct = {
        id: 1,
        name: 'Jeruk',
        code: null,
        sell_by: 'berat',
        price: 20_000,
        wholesale_price: null,
        wholesale_min_gram: null,
        markdown_price: null,
    };

    test('prices only the rows with a product and an amount, blank discounts as none', () => {
        const rows = [
            { key: 0, productId: '1', quantity: '1500', discount: '' },
            { key: 1, productId: '', quantity: '2', discount: '' },
            { key: 2, productId: '1', quantity: '', discount: '' },
            { key: 3, productId: '1', quantity: '500', discount: '1000' },
        ];

        expect(cartOf(rows, [jeruk])).toEqual([
            { product: jeruk, quantity: 1_500, discount: 0 },
            { product: jeruk, quantity: 500, discount: 1_000 },
        ]);
    });
});

test('the items add up from what is left of each line', () => {
    const item = (subtotal: number): OrderItem => ({
        id: subtotal,
        product_id: 1,
        product_name: 'Parsel',
        sell_by: 'paket',
        price: subtotal,
        quantity: 1,
        discount: 0,
        subtotal,
    });

    expect(itemsTotal([item(100_000), item(50_500)])).toBe(150_500);
});
