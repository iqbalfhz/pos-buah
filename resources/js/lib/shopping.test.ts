import { expect, test } from 'vite-plus/test';

import { formatKilograms, orderLines, suggestedAmounts } from '@/lib/shopping';
import type { ShoppingItem } from '@/types';

function fruit(id: number, name: string, kilograms: number): ShoppingItem {
    return {
        id,
        name,
        code: null,
        sell_by: 'berat',
        price: 20_000,
        wholesale_price: null,
        wholesale_min_gram: null,
        stock: 0,
        avg_cost: 15_000,
        is_active: true,
        shelf_life_days: null,
        used_last_week: 7_000,
        kilograms,
    };
}

const jeruk = fruit(1, 'Jeruk Medan', 2);
const mangga = fruit(2, 'Mangga', 1);
const apel = fruit(3, 'Apel', 3);

test('every fruit starts at the suggested kilograms', () => {
    const groups = [
        { supplier: null, items: [jeruk, mangga] },
        { supplier: null, items: [apel] },
    ];

    expect(suggestedAmounts(groups)).toEqual({ 1: '2', 2: '1', 3: '3' });
});

test('only fruit with more than zero kilograms is ordered, also part of a kilogram', () => {
    expect(orderLines([jeruk, mangga, apel], { 1: '2.5', 2: '', 3: '0' })).toEqual([
        { id: 1, name: 'Jeruk Medan', kilograms: 2.5 },
    ]);
    expect(orderLines([jeruk, mangga, apel], { 1: '-1', 2: 'abc' })).toEqual([]);
});

test('kilograms read the way the store writes weights', () => {
    expect(formatKilograms(3)).toBe('3 kg');
    expect(formatKilograms(2.5)).toBe('2,5 kg');
});
