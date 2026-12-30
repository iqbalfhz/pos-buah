import { describe, expect, test } from 'vite-plus/test';

import { cartOf, describeDueOrder, itemsTotal, orderSlipLines, pickupTiming } from '@/lib/orders';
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
    const due = (pickupOn: string, isDelivery = false) => ({
        customer_name: 'Bu Sari',
        pickup_on: pickupOn,
        is_delivery: isDelivery,
    });

    test('says when an order is picked up today, or how late it is', () => {
        expect(describeDueOrder(due('2026-12-24'), '2026-12-24')).toBe('Pesanan Bu Sari diambil hari ini');
        expect(describeDueOrder(due('2026-12-22'), '2026-12-24')).toBe('Pesanan Bu Sari lewat 2 hari, belum diambil');
    });

    test('says when an order is delivered instead', () => {
        expect(describeDueOrder(due('2026-12-24', true), '2026-12-24')).toBe('Pesanan Bu Sari diantar hari ini');
        expect(describeDueOrder(due('2026-12-23', true), '2026-12-24')).toBe(
            'Pesanan Bu Sari lewat 1 hari, belum diantar',
        );
    });
});

describe('orderSlipLines', () => {
    const pickup = {
        customer_name: 'Bu Sari',
        phone: '0812 3456 7890',
        pickup_on: '2026-12-24',
        note: null,
        is_delivery: false,
        delivery_address: null,
        delivery_time: null,
    };
    const delivery = {
        ...pickup,
        note: 'Pita merah',
        is_delivery: true,
        delivery_address: 'Jl. Kenanga 7, Bekasi',
        delivery_time: 'sekitar 10.00',
    };

    test('a pickup says who ordered and the day', () => {
        expect(orderSlipLines(pickup)).toEqual(['Pemesan: Bu Sari', 'Diambil: Kamis, 24 Desember 2026']);
    });

    test('a delivery tells the courier where to go and whom to call', () => {
        expect(orderSlipLines(delivery)).toEqual([
            'Pemesan: Bu Sari',
            'Diantar: Kamis, 24 Desember 2026, sekitar 10.00',
            'Alamat: Jl. Kenanga 7, Bekasi',
            'WA: 0812 3456 7890',
            'Catatan: Pita merah',
        ]);
    });

    test('leaves out what the viewer may not see, and a time not set', () => {
        const hidden = { ...delivery, phone: null, delivery_address: null, delivery_time: null, note: null };

        expect(orderSlipLines(hidden)).toEqual(['Pemesan: Bu Sari', 'Diantar: Kamis, 24 Desember 2026']);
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
