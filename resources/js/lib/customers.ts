import { formatRupiah } from '@/lib/products';
import type { BonCustomer } from '@/types';

/** An empty limit lets the customer owe any amount, and zero lets them owe nothing. */
export function formatDebtLimit(limit: number | null): string {
    if (limit === null) {
        return 'Tanpa batas';
    }

    return limit === 0 ? 'Tidak boleh bon' : formatRupiah(limit);
}

/** How much more the customer may owe, or `null` when they have no limit. */
export function bonRoom(customer: BonCustomer): number | null {
    if (customer.debt_limit === null) {
        return null;
    }

    return Math.max(0, customer.debt_limit - customer.debt);
}

/** How long the oldest unpaid bon has waited, in store days. */
export function formatDebtDays(days: number): string {
    return days === 0 ? 'Hari ini' : `${days} hari`;
}
