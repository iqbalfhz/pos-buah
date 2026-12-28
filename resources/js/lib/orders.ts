import type { CartLine } from '@/lib/pricing';
import { formatStoreDate } from '@/lib/shifts';
import type { CashierProduct, OrderItem, OrderStatus } from '@/types';

const MS_PER_DAY = 86_400_000;

export const ORDER_STATUS_LABELS: Record<OrderStatus, string> = {
    menunggu: 'Menunggu',
    diambil: 'Diambil',
    dibatalkan: 'Dibatalkan',
};

/** One product line of the order form, as typed. */
export interface OrderRow {
    key: number;
    productId: string;
    quantity: string;
    discount: string;
}

export interface PickupTiming {
    label: string;
    isLate: boolean;
}

/**
 * "Hari ini", "Besok", or how late a pickup is, from store days like "2026-12-24". `null` for later
 * days, which show their date.
 */
export function pickupTiming(pickupOn: string, today: string): PickupTiming | null {
    const days = Math.round((Date.parse(pickupOn) - Date.parse(today)) / MS_PER_DAY);

    if (days < 0) {
        return { label: `Lewat ${-days} hari`, isLate: true };
    }
    if (days === 0) {
        return { label: 'Hari ini', isLate: false };
    }

    return days === 1 ? { label: 'Besok', isLate: false } : null;
}

/** For an order due today or late, as Perlu dicek lists it. */
export function describeDueOrder(customerName: string, pickupOn: string, today: string): string {
    const timing = pickupTiming(pickupOn, today);

    return timing?.isLate
        ? `Pesanan ${customerName} ${timing.label.toLowerCase()}, belum diambil`
        : `Pesanan ${customerName} diambil hari ini`;
}

/** Like "Kamis, 24 Desember 2026". */
export function formatPickupDay(pickupOn: string): string {
    return formatStoreDate(Date.parse(pickupOn));
}

/** The lines ready to price: with a product and an amount. A blank discount is none. */
export function cartOf(rows: OrderRow[], products: CashierProduct[]): CartLine[] {
    return rows.flatMap((row) => {
        const product = products.find((option) => String(option.id) === row.productId);
        const quantity = Number(row.quantity);

        return product && quantity > 0 ? [{ product, quantity, discount: Number(row.discount) || 0 }] : [];
    });
}

export function itemsTotal(items: OrderItem[]): number {
    return items.reduce((total, item) => total + item.subtotal, 0);
}
