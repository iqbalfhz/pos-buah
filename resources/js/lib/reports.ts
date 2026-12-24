import { formatQuantity } from '@/lib/products';
import type { Earnings, MovementKind, Payments, Period, ProductEarnings, StockLine } from '@/types';

const MINUTES_PER_HOUR = 60;

// Store days arrive as plain dates, which JavaScript reads as midnight UTC.
const dayFormat = new Intl.DateTimeFormat('id-ID', { dateStyle: 'full', timeZone: 'UTC' });
const shortDayFormat = new Intl.DateTimeFormat('id-ID', { dateStyle: 'medium', timeZone: 'UTC' });

export const PERIOD_LABELS: Record<Period, string> = {
    hari: 'Hari',
    minggu: 'Minggu',
    bulan: 'Bulan',
};

export const MOVEMENT_LABELS: Record<MovementKind, string> = {
    masuk: 'Stok masuk',
    terjual: 'Terjual',
    batal: 'Batal',
    terbuang: 'Terbuang',
    packing: 'Packing',
    opname: 'Stok opname',
    batal_masuk: 'Batal stok masuk',
    batal_terbuang: 'Batal terbuang',
    batal_packing: 'Batal packing',
};

export function formatDay(date: string): string {
    return dayFormat.format(new Date(date));
}

export function formatDays(first: string, last: string): string {
    return first === last ? formatDay(first) : shortDayFormat.formatRange(new Date(first), new Date(last));
}

export function formatDuration(minutes: number): string {
    const hours = Math.floor(minutes / MINUTES_PER_HOUR);
    const rest = minutes % MINUTES_PER_HOUR;

    return hours > 0 ? `${hours} jam ${rest} menit` : `${rest} menit`;
}

/** What was sold: money in, less bon paid off from earlier sales, plus new bon not paid yet. */
export function salesOf(payments: Payments): number {
    const moneyIn = payments.cash + payments.qris + payments.transfer;

    return moneyIn - payments.bon_paid + payments.bon;
}

/** Like "dari Bu Ani · oleh Iqbal" or "38 transaksi · oleh Rina". */
export function describeLine(line: StockLine): string {
    const parts = [
        line.transactions !== null && `${line.transactions} transaksi`,
        line.supplier_name !== null && `dari ${line.supplier_name}`,
        line.note,
        line.user_name !== null && `oleh ${line.user_name}`,
    ];

    return parts.filter(Boolean).join(' · ');
}

/** What rounding sale totals to Rp500 added to the products' sales, which belongs to no product. */
export function roundingOf(total: Earnings, products: Pick<ProductEarnings, 'sales'>[]): number {
    const productSales = products.reduce((sum, product) => sum + product.sales, 0);

    return total.sales - total.tax - productSales;
}

/** What a product sold and threw away, for a phone, where those columns don't fit. */
export function productQuantities(product: Pick<ProductEarnings, 'sell_by' | 'sold' | 'discarded_quantity'>): string {
    const sold = product.sold > 0 ? `${formatQuantity(product.sell_by, product.sold)} terjual` : 'Tidak terjual';
    if (product.discarded_quantity === 0) {
        return sold;
    }

    return `${sold}, ${formatQuantity(product.sell_by, product.discarded_quantity)} terbuang`;
}
