import { expect, test } from 'vite-plus/test';

import { changedToday, markdownLine, wholesaleLine } from '@/lib/labels';
import type { PriceLabel } from '@/types';

function label(id: number, changes: Partial<PriceLabel> = {}): PriceLabel {
    return {
        id,
        name: 'Jeruk Medan',
        code: null,
        sell_by: 'berat',
        price: 30_000,
        wholesale_price: null,
        wholesale_min_gram: null,
        stock: 0,
        avg_cost: 20_000,
        is_active: true,
        shelf_life_days: null,
        changed_today: false,
        markdown_price: null,
        ...changes,
    };
}

test('only the labels whose prices changed today start ticked', () => {
    const labels = [label(1, { changed_today: true }), label(2), label(3, { changed_today: true })];

    expect(changedToday(labels)).toEqual(new Set([1, 3]));
});

test('a label shows wholesale only when the fruit has it', () => {
    expect(wholesaleLine(label(1, { wholesale_price: 28_000, wholesale_min_gram: 5_000 }))).toBe(
        'Grosir Rp28.000/kg mulai 5 kg',
    );
    expect(wholesaleLine(label(1))).toBeNull();
});

test('a label hides wholesale while an obral is as cheap, since the cashier takes the obral then', () => {
    const wholesale = { wholesale_price: 25_000, wholesale_min_gram: 5_000 };

    expect(wholesaleLine(label(1, { ...wholesale, markdown_price: 25_000 }))).toBeNull();
    expect(wholesaleLine(label(1, { ...wholesale, markdown_price: 26_000 }))).toBe('Grosir Rp25.000/kg mulai 5 kg');
});

test('a label on obral says so, with the usual price beside it', () => {
    expect(markdownLine(label(1, { markdown_price: 24_000 }))).toBe('Obral hari ini, biasanya Rp30.000');
    expect(markdownLine(label(1))).toBeNull();
});
