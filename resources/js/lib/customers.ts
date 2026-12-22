import { formatRupiah } from '@/lib/products';

/** An empty limit lets the customer owe any amount, and zero lets them owe nothing. */
export function formatDebtLimit(limit: number | null): string {
    if (limit === null) {
        return 'Tanpa batas';
    }

    return limit === 0 ? 'Tidak boleh bon' : formatRupiah(limit);
}
