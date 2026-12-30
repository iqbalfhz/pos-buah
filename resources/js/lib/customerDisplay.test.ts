import { describe, expect, test } from 'vite-plus/test';

import { cartMessage, type DisplayScreen, nextScreen, paidMessage } from '@/lib/customerDisplay';
import { priceCart } from '@/lib/pricing';
import type { CashierProduct, ReceiptSale } from '@/types';

const mangga: CashierProduct = {
    id: 1,
    name: 'Mangga',
    code: null,
    sell_by: 'berat',
    price: 20_000,
    wholesale_price: null,
    wholesale_min_gram: null,
    markdown_price: 16_000,
};
const parsel: CashierProduct = {
    ...mangga,
    id: 2,
    name: 'Parsel',
    sell_by: 'paket',
    price: 75_000,
    markdown_price: null,
};

describe('cartMessage', () => {
    test('shows each line as the customer reads it, with the totals', () => {
        const lines = [
            { product: mangga, quantity: 1_500, discount: 2_000 },
            { product: parsel, quantity: 1, discount: 0 },
        ];

        expect(cartMessage(lines, priceCart(lines, 10))).toEqual({
            kind: 'cart',
            lines: [
                {
                    name: 'Mangga',
                    quantity: '1,5 kg',
                    price: 'Rp16.000/kg',
                    isMarkdown: true,
                    discount: 2_000,
                    subtotal: 22_000,
                },
                {
                    name: 'Parsel',
                    quantity: '1 paket',
                    price: 'Rp75.000/paket',
                    isMarkdown: false,
                    discount: 0,
                    subtotal: 75_000,
                },
            ],
            cartDiscount: 0,
            itemsTotal: 97_000,
            tax: 9_700,
            total: 106_500,
        });
    });

    test('shows the potongan apart from the lines, which leave it out', () => {
        const lines = [{ product: parsel, quantity: 2, discount: 0 }];

        expect(cartMessage(lines, priceCart(lines, 0, 5_000))).toMatchObject({
            lines: [{ subtotal: 150_000 }],
            cartDiscount: 5_000,
            itemsTotal: 145_000,
            total: 145_000,
        });
    });

    test('leaves out a quantity the cashier has not typed yet', () => {
        const lines = [{ product: mangga, quantity: 0, discount: 0 }];

        expect(cartMessage(lines, priceCart(lines, 0)).lines[0].quantity).toBe('');
    });
});

test('paidMessage shows what was due now, after an order deposit', () => {
    const sale: ReceiptSale = {
        number: '21-12-26-0001',
        tax_percent: 0,
        tax: 0,
        total: 150_000,
        deposit: 50_000,
        payment_method: 'cash',
        paid_amount: 120_000,
        change_amount: 20_000,
        created_at: '2026-12-21T03:00:00Z',
    };

    expect(paidMessage(sale)).toEqual({
        kind: 'paid',
        due: 100_000,
        method: 'cash',
        paid: 120_000,
        change: 20_000,
        cashPart: 0,
    });
});

test('paidMessage shows the cash part of a split payment', () => {
    const sale: ReceiptSale = {
        number: '21-12-26-0002',
        tax_percent: 0,
        tax: 0,
        total: 75_000,
        payment_method: 'transfer',
        paid_amount: 75_000,
        change_amount: 0,
        cash_part: 50_000,
        created_at: '2026-12-21T03:00:00Z',
    };

    expect(paidMessage(sale)).toMatchObject({ due: 75_000, method: 'transfer', cashPart: 50_000 });
});

describe('nextScreen', () => {
    const idle: DisplayScreen = { kind: 'idle' };
    const paid: DisplayScreen = { kind: 'paid', due: 16_000, method: 'cash', paid: 20_000, change: 4_000, cashPart: 0 };
    const lines = [{ product: mangga, quantity: 1_000, discount: 0 }];
    const cart = cartMessage(lines, priceCart(lines, 0));
    const emptyCart = cartMessage([], priceCart([], 0));

    test('follows the cart, and rests when it is empty', () => {
        expect(nextScreen(idle, cart)).toBe(cart);
        expect(nextScreen(cart, emptyCart)).toEqual(idle);
    });

    test('keeps the change on screen while the cashier starts over, until a new fruit comes in', () => {
        expect(nextScreen(cart, paid)).toBe(paid);
        expect(nextScreen(paid, emptyCart)).toBe(paid);
        expect(nextScreen(paid, cart)).toBe(cart);
    });

    test('ignores a screen asking for the cart', () => {
        expect(nextScreen(cart, { kind: 'hello' })).toBe(cart);
    });
});
