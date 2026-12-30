import type { CartLine } from '@/lib/pricing';
import { formatStoreDate } from '@/lib/shifts';
import type { CashierProduct, Order, OrderItem, OrderStatus } from '@/types';

const MS_PER_DAY = 86_400_000;

export const ORDER_STATUS_LABELS: Record<OrderStatus, string> = {
    menunggu: 'Menunggu',
    // Picked up or delivered.
    diambil: 'Selesai',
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

type SlipOrder = Pick<
    Order,
    'customer_name' | 'phone' | 'pickup_on' | 'note' | 'is_delivery' | 'delivery_address' | 'delivery_time'
>;

/** "diambil", or "diantar" for an order the store's courier brings. */
export function handoverOf(order: Pick<Order, 'is_delivery'>): string {
    return order.is_delivery ? 'diantar' : 'diambil';
}

/** For an order due today or late, as Perlu dicek lists it. */
export function describeDueOrder(
    order: Pick<Order, 'customer_name' | 'pickup_on' | 'is_delivery'>,
    today: string,
): string {
    const timing = pickupTiming(order.pickup_on, today);
    const handover = handoverOf(order);

    return timing?.isLate
        ? `Pesanan ${order.customer_name} ${timing.label.toLowerCase()}, belum ${handover}`
        : `Pesanan ${order.customer_name} ${handover} hari ini`;
}

/**
 * Who ordered and when it's handed over, above the slip's items. A delivery adds where to and whom to
 * call, as far as the viewer may see them.
 */
export function orderSlipLines(order: SlipOrder): string[] {
    const day = formatPickupDay(order.pickup_on);
    const lines = order.is_delivery
        ? [
              `Diantar: ${[day, order.delivery_time].filter(Boolean).join(', ')}`,
              order.delivery_address && `Alamat: ${order.delivery_address}`,
              order.phone && `WA: ${order.phone}`,
          ]
        : [`Diambil: ${day}`];

    return [`Pemesan: ${order.customer_name}`, ...lines, order.note && `Catatan: ${order.note}`].filter(
        (line): line is string => Boolean(line),
    );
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
