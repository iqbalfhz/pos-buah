import { formatQuantity, formatRupiah } from '@/lib/products';
import type { PaymentMethod, ReceiptSale, SaleItem } from '@/types';

export const PAYMENT_LABELS: Record<PaymentMethod, string> = {
    cash: 'Tunai',
    qris: 'QRIS',
    transfer: 'Transfer',
    bon: 'Bon',
};

/** The ways to pay that bring the money in at once, without bon. */
export const MONEY_OPTIONS = (['cash', 'qris', 'transfer'] as const).map((value) => ({
    value,
    label: PAYMENT_LABELS[value],
}));

/** The Rp500 rounding as a signed amount, like +Rp103 or −Rp200. */
export function formatRounding(amount: number): string {
    return amount > 0 ? `+${formatRupiah(amount)}` : formatRupiah(amount);
}

/** What the Rp500 rounding added to the sale, or took off it. */
export function roundingOf(sale: Pick<ReceiptSale, 'total' | 'tax'>, itemsTotal: number): number {
    return sale.total - itemsTotal - sale.tax;
}

/** Like "1,25 kg × Rp40.000". */
export function formatItemPrice(item: SaleItem): string {
    const price = `${formatQuantity(item.sell_by, item.quantity)} × ${formatRupiah(item.price)}`;

    return item.is_markdown ? `${price} (obral)` : price;
}

/** A receipt line before its discount. */
export function amountBeforeDiscount(item: SaleItem): number {
    return item.subtotal + item.discount;
}

/** Tags the cashier screen kept for "Transaksi baru", so each new sale throws away the old copy. */
export const CASHIER_SCREEN = 'cashier-screen';
