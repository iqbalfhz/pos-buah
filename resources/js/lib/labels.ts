import { describeWholesale } from '@/lib/products';
import type { PriceLabel } from '@/types';

/** Ids of the products whose prices changed, or that were added, today. */
export function changedToday(labels: PriceLabel[]): Set<number> {
    return new Set(labels.filter((label) => label.changed_today).map((label) => label.id));
}

/** Like "Grosir Rp28.000/kg mulai 5 kg". `null` for fruit not sold wholesale, and for paket. */
export function wholesaleLine(label: PriceLabel): string | null {
    if (label.wholesale_price === null || label.wholesale_min_gram === null) {
        return null;
    }

    return `Grosir ${describeWholesale(label.wholesale_price, label.wholesale_min_gram)}`;
}
