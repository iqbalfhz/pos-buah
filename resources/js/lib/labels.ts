import { describeWholesale, formatRupiah } from '@/lib/products';
import type { PriceLabel } from '@/types';

/** Ids of the products whose prices changed, or that were added, today. */
export function changedToday(labels: PriceLabel[]): Set<number> {
    return new Set(labels.filter((label) => label.changed_today).map((label) => label.id));
}

/**
 * Like "Grosir Rp28.000/kg mulai 5 kg". `null` for fruit not sold wholesale, for paket, and while an
 * obral at that price or less makes wholesale moot.
 */
export function wholesaleLine(label: PriceLabel): string | null {
    if (label.wholesale_price === null || label.wholesale_min_gram === null) {
        return null;
    }
    if (label.markdown_price !== null && label.markdown_price <= label.wholesale_price) {
        return null;
    }

    return `Grosir ${describeWholesale(label.wholesale_price, label.wholesale_min_gram)}`;
}

/** `null` for a product without obral today. */
export function markdownLine(label: PriceLabel): string | null {
    return label.markdown_price === null ? null : `Obral hari ini, biasanya ${formatRupiah(label.price)}`;
}
