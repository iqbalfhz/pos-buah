// Mirrors the server's return pricing (src/actions/sale_returns.rs and SaleItem in src/models/sale.rs)
// so the cashier sees the refund before saving. The server still prices every return itself.
import { lineFullPrice, roundTotal } from '@/lib/pricing';
import type { ReturnableItem, ReturnReceipt, Sale, SaleItem } from '@/types';

interface ReturnedSale {
    tax_percent: Sale['tax_percent'];
    /** The sale's total less what earlier returns paid back. */
    remaining_total: number;
}

export interface Refund {
    refund: number;
    /** What is left of the sale's total once this return paid back. */
    remaining: number;
}

/** What `quantity` of a line comes to, with its share of the line's discount and potongan taken off. */
export function subtotalOf(item: SaleItem, quantity: number): number {
    const fullPrice = lineFullPrice(item, item.price, quantity);
    const discounts = item.discount + (item.cart_discount ?? 0);
    const discount = Math.floor((discounts * quantity) / item.quantity);

    return fullPrice - discount;
}

/**
 * What is left is billed again at the receipt's tax, and the customer gets back what the total drops by.
 * `quantities` are by sale item, and none takes back more than is left of its line.
 */
export function refundOf(items: ReturnableItem[], quantities: Record<number, number>, sale: ReturnedSale): Refund {
    const itemsTotal = items.reduce((total, item) => {
        const returned = Math.min(quantities[item.id] ?? 0, item.left);

        return total + subtotalOf(item, item.left - returned);
    }, 0);
    const tax = Math.floor((itemsTotal * sale.tax_percent) / 100);
    const refund = Math.max(0, sale.remaining_total - roundTotal(itemsTotal + tax));

    return { refund, remaining: sale.remaining_total - refund };
}

/** What was left of the total once the return `id`, and those before it, paid back. */
export function remainingAfter(total: number, returns: ReturnReceipt[], id: number): number {
    return returns.filter((earlier) => earlier.id <= id).reduce((left, earlier) => left - earlier.refund, total);
}
