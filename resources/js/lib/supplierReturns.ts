import type { Returned, StockEntry, SupplierReturn } from '@/types';

/**
 * The price `quantity` of a stock entry was bought for, rounded to the rupiah as the server counts it.
 * The last of it takes what is left of the price, so its returns add up to the price exactly.
 */
export function priceOfReturning(
    entry: Pick<StockEntry, 'quantity' | 'cost'>,
    quantity: number,
    returned: Returned,
): number {
    if (quantity === entry.quantity - returned.quantity) {
        return entry.cost - returned.cost;
    }

    return Math.round((entry.cost * quantity) / entry.quantity);
}

/** Where a return's money went: off the debt, into the drawer, or outside it. */
export function describeRefund(supplierReturn: Pick<SupplierReturn, 'on_credit' | 'shift_id'>): string {
    if (supplierReturn.on_credit) {
        return 'Potong utang';
    }

    return supplierReturn.shift_id === null ? 'Uang di luar laci' : 'Uang masuk laci';
}
