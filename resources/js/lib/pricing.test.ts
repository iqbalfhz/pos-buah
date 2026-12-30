import { describe, expect, test } from 'vite-plus/test';

import { priceCart, roundTotal, withoutPastMarkdowns } from '@/lib/pricing';
import type { CashierProduct } from '@/types';

function weighed(id: number, price: number, wholesale?: { price: number; minGram: number }): CashierProduct {
    return {
        id,
        name: `Buah ${id}`,
        code: null,
        sell_by: 'berat',
        price,
        wholesale_price: wholesale?.price ?? null,
        wholesale_min_gram: wholesale?.minGram ?? null,
        markdown_price: null,
    };
}

// The same cases as tests/sales.rs, so the screen and the server agree.
describe('priceCart', () => {
    test('prices weighed fruit by the gram and drops rupiah fractions', () => {
        const cart = priceCart(
            [
                { product: weighed(1, 19_500), quantity: 1_250, discount: 0 },
                { product: weighed(2, 28_000), quantity: 650, discount: 0 },
                { product: weighed(3, 21_645), quantity: 500, discount: 0 },
            ],
            0,
        );

        expect(cart.lines.map((line) => line.subtotal)).toEqual([24_375, 18_200, 10_822]);
        expect(cart.itemsTotal).toBe(53_397);
        expect(cart.total).toBe(53_500);
    });

    test('uses wholesale once one sale holds the minimum weight of a fruit', () => {
        const jeruk = weighed(1, 20_000, { price: 18_000, minGram: 5_000 });

        const wholesale = priceCart(
            [
                { product: jeruk, quantity: 3_000, discount: 0 },
                { product: jeruk, quantity: 2_000, discount: 0 },
            ],
            0,
        );
        expect(wholesale.lines.map((line) => [line.price, line.isWholesale])).toEqual([
            [18_000, true],
            [18_000, true],
        ]);
        expect(wholesale.total).toBe(90_000);

        const retail = priceCart([{ product: jeruk, quantity: 4_999, discount: 0 }], 0);
        expect(retail.lines[0]).toEqual({
            price: 20_000,
            isWholesale: false,
            isMarkdown: false,
            fullPrice: 99_980,
            subtotal: 99_980,
        });
        expect(retail.total).toBe(100_000);
    });

    test('sells at obral when it is cheaper than the usual price, grosir included', () => {
        const mangga = { ...weighed(1, 20_000, { price: 15_000, minGram: 5_000 }), markdown_price: 16_000 };

        const markdown = priceCart([{ product: mangga, quantity: 1_000, discount: 0 }], 0);
        expect(markdown.lines[0]).toEqual({
            price: 16_000,
            isWholesale: false,
            isMarkdown: true,
            fullPrice: 16_000,
            subtotal: 16_000,
        });

        const wholesale = priceCart([{ product: mangga, quantity: 6_000, discount: 0 }], 0);
        expect(wholesale.lines[0]).toMatchObject({ price: 15_000, isWholesale: true, isMarkdown: false });
    });

    test('counts pakets by the piece', () => {
        const parsel: CashierProduct = { ...weighed(1, 75_000), sell_by: 'paket' };

        expect(priceCart([{ product: parsel, quantity: 2, discount: 0 }], 0).total).toBe(150_000);
    });

    test('takes discounts off before adding tax', () => {
        const parsel: CashierProduct = { ...weighed(2, 75_000), sell_by: 'paket' };
        const cart = priceCart(
            [
                { product: weighed(1, 19_500), quantity: 1_250, discount: 2_375 },
                { product: parsel, quantity: 1, discount: 0 },
            ],
            11,
        );

        expect(cart.lines.map((line) => line.subtotal)).toEqual([22_000, 75_000]);
        expect(cart).toMatchObject({ fullPrice: 99_375, discount: 2_375, itemsTotal: 97_000, tax: 10_670 });
        expect(cart.total).toBe(107_500);
    });
});

test('roundTotal rounds to the nearest Rp500 with halves going down', () => {
    expect(roundTotal(24_375)).toBe(24_500);
    expect(roundTotal(24_200)).toBe(24_000);
    expect(roundTotal(24_250)).toBe(24_000);
    expect(roundTotal(42_575)).toBe(42_500);
});

test('withoutPastMarkdowns ends obral kept on this PC from an earlier store day', () => {
    const products = [{ ...weighed(1, 20_000), markdown_price: 16_000 }];

    expect(withoutPastMarkdowns(products, '2026-12-21', '2026-12-21')).toEqual(products);
    expect(withoutPastMarkdowns(products, '2026-12-21', '2026-12-22')[0].markdown_price).toBeNull();
});
