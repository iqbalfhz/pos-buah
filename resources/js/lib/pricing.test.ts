import { describe, expect, test } from 'vite-plus/test';

import { priceCart, roundTotal } from '@/lib/pricing';
import type { CashierProduct } from '@/types';

function weighed(id: number, price: number, wholesale?: { price: number; minGram: number }): CashierProduct {
    return {
        id,
        name: `Buah ${id}`,
        sell_by: 'berat',
        price,
        wholesale_price: wholesale?.price ?? null,
        wholesale_min_gram: wholesale?.minGram ?? null,
    };
}

// The same cases as tests/sales.rs, so the screen and the server agree.
describe('priceCart', () => {
    test('prices weighed fruit by the gram and drops rupiah fractions', () => {
        const cart = priceCart([
            { product: weighed(1, 19_500), quantity: 1_250 },
            { product: weighed(2, 28_000), quantity: 650 },
            { product: weighed(3, 21_645), quantity: 500 },
        ]);

        expect(cart.lines.map((line) => line.subtotal)).toEqual([24_375, 18_200, 10_822]);
        expect(cart.itemsTotal).toBe(53_397);
        expect(cart.total).toBe(53_500);
    });

    test('uses wholesale once one sale holds the minimum weight of a fruit', () => {
        const jeruk = weighed(1, 20_000, { price: 18_000, minGram: 5_000 });

        const wholesale = priceCart([
            { product: jeruk, quantity: 3_000 },
            { product: jeruk, quantity: 2_000 },
        ]);
        expect(wholesale.lines.map((line) => [line.price, line.isWholesale])).toEqual([
            [18_000, true],
            [18_000, true],
        ]);
        expect(wholesale.total).toBe(90_000);

        const retail = priceCart([{ product: jeruk, quantity: 4_999 }]);
        expect(retail.lines[0]).toEqual({ price: 20_000, isWholesale: false, subtotal: 99_980 });
        expect(retail.total).toBe(100_000);
    });

    test('counts pakets by the piece', () => {
        const parsel: CashierProduct = { ...weighed(1, 75_000), sell_by: 'paket' };

        expect(priceCart([{ product: parsel, quantity: 2 }]).total).toBe(150_000);
    });
});

test('roundTotal rounds to the nearest Rp500 with halves going down', () => {
    expect(roundTotal(24_375)).toBe(24_500);
    expect(roundTotal(24_200)).toBe(24_000);
    expect(roundTotal(24_250)).toBe(24_000);
    expect(roundTotal(42_575)).toBe(42_500);
});
