import { expect, test } from 'vite-plus/test';

import { formatItemPrice } from '@/lib/sales';
import type { SaleItem } from '@/types';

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
