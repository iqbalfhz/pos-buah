import { describe, expect, test } from 'vite-plus/test';

import { heldToday, holdCart, restoreLines } from '@/lib/heldCarts';
import type { CashierProduct } from '@/types';

const jeruk: CashierProduct = {
    id: 1,
    name: 'Jeruk Medan',
    code: 12,
    sell_by: 'berat',
    price: 20_000,
    wholesale_price: null,
    wholesale_min_gram: null,
    markdown_price: null,
};
const parsel: CashierProduct = { ...jeruk, id: 2, name: 'Parsel', code: null, sell_by: 'paket', price: 75_000 };
const morning = new Date('2026-12-21T03:00:00Z');

describe('holding a cart', () => {
    test('keeps each line by product, as the cashier typed it, under a trimmed name', () => {
        const lines = [
            { product: jeruk, quantity: '1250', discount: '500' },
            { product: parsel, quantity: '', discount: '' },
        ];

        const cart = holdCart(lines, '  Ibu kerudung biru ', morning);

        expect(cart).toMatchObject({
            name: 'Ibu kerudung biru',
            held_at: '2026-12-21T03:00:00.000Z',
            lines: [
                { product_id: 1, product_name: 'Jeruk Medan', quantity: '1250', discount: '500' },
                { product_id: 2, product_name: 'Parsel', quantity: '', discount: '' },
            ],
        });
        expect(cart.id).not.toBe(holdCart(lines, '', morning).id);
    });

    test('keeps the potongan as typed', () => {
        const lines = [{ product: parsel, quantity: '2', discount: '' }];

        expect(holdCart(lines, '', morning, '5000').cart_discount).toBe('5000');
        expect(holdCart(lines, '', morning).cart_discount).toBe('');
    });

    test('forgets carts held on an earlier store day', () => {
        const lines = [{ product: jeruk, quantity: '1000', discount: '' }];
        // 23.30 WIB is still the 20th, and 00.30 WIB is already the 21st.
        const lastNight = holdCart(lines, '', new Date('2026-12-20T16:30:00Z'));
        const afterMidnight = holdCart(lines, '', new Date('2026-12-20T17:30:00Z'));

        expect(heldToday([lastNight, afterMidnight], morning)).toEqual([afterMidnight]);
    });

    test("comes back at today's products, without the ones that stopped selling", () => {
        const cart = holdCart(
            [
                { product: jeruk, quantity: '1250', discount: '500' },
                { product: parsel, quantity: '1', discount: '' },
            ],
            '',
            morning,
        );
        const cheaper = { ...jeruk, price: 18_000 };

        expect(restoreLines(cart, [cheaper])).toEqual({
            lines: [{ product: cheaper, quantity: '1250', discount: '500' }],
            dropped: ['Parsel'],
        });
    });
});
