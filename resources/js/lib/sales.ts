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

export type PaymentPart = { method: PaymentMethod; amount: number };

type PaidSale = Pick<ReceiptSale, 'payment_method' | 'paid_amount' | 'total' | 'cash_part'>;

/** Paid partly in cash and the rest by QRIS or transfer (bayar campuran), with no change. */
export function isSplit(sale: Pick<ReceiptSale, 'cash_part'>): boolean {
    return (sale.cash_part ?? 0) > 0;
}

/** How a sale was paid: one way, or cash first and QRIS or transfer for the rest. */
export function paymentParts(sale: PaidSale): PaymentPart[] {
    if (!isSplit(sale)) {
        return [{ method: sale.payment_method, amount: sale.paid_amount }];
    }

    const cashPart = sale.cash_part ?? 0;

    return [
        { method: 'cash', amount: cashPart },
        { method: sale.payment_method, amount: sale.total - cashPart },
    ];
}

/** Returns pay back the way the sale was paid, or in cash when any of it was paid in cash. */
export function refundMethod(sale: Pick<ReceiptSale, 'payment_method' | 'cash_part'>): PaymentMethod {
    return isSplit(sale) ? 'cash' : sale.payment_method;
}

/** Like "QRIS", or "Tunai + QRIS" for a split payment. */
export function paymentLabel(sale: Pick<ReceiptSale, 'payment_method' | 'cash_part'>): string {
    const label = PAYMENT_LABELS[sale.payment_method];

    return isSplit(sale) ? `${PAYMENT_LABELS.cash} + ${label}` : label;
}

/** The Rp500 rounding as a signed amount, like +Rp103 or −Rp200. */
export function formatRounding(amount: number): string {
    return amount > 0 ? `+${formatRupiah(amount)}` : formatRupiah(amount);
}

/** What the Rp500 rounding added to the sale, or took off it. A delivery's ongkir comes after it. */
export function roundingOf(sale: Pick<ReceiptSale, 'total' | 'tax' | 'shipping_fee'>, itemsTotal: number): number {
    return sale.total - itemsTotal - sale.tax - (sale.shipping_fee ?? 0);
}

/** Like "1,25 kg × Rp40.000". */
export function formatItemPrice(item: SaleItem): string {
    const price = `${formatQuantity(item.sell_by, item.quantity)} × ${formatRupiah(item.price)}`;

    return item.is_markdown ? `${price} (obral)` : price;
}

/** A receipt line before its discount and its share of the potongan. */
export function amountBeforeDiscount(item: SaleItem): number {
    return item.subtotal + item.discount + (item.cart_discount ?? 0);
}

/** The potongan per struk, which the receipt shows once under its lines. */
export function cartDiscountOf(items: SaleItem[]): number {
    return items.reduce((total, item) => total + (item.cart_discount ?? 0), 0);
}

/** Tags the cashier screen kept for "Transaksi baru", so each new sale throws away the old copy. */
export const CASHIER_SCREEN = 'cashier-screen';
