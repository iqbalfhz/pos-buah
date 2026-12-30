import { formatQuantity, formatRupiah } from '@/lib/products';
import type {
    CashierSales,
    Earnings,
    HourlySales,
    HourSales,
    MovementKind,
    Payments,
    Period,
    ProductEarnings,
    StockLine,
    StockNote,
    SupplierPurchases,
} from '@/types';

const MINUTES_PER_HOUR = 60;
const NO_SUPPLIER = 'Tanpa pemasok';

export type PurchaseTotals = Omit<SupplierPurchases, 'supplier_id' | 'supplier_name'>;

export interface DrawerNote {
    text: string;
    isShort: boolean;
}

// Store days arrive as plain dates, which JavaScript reads as midnight UTC.
const dayFormat = new Intl.DateTimeFormat('id-ID', { dateStyle: 'full', timeZone: 'UTC' });
const shortDayFormat = new Intl.DateTimeFormat('id-ID', { dateStyle: 'medium', timeZone: 'UTC' });
const monthFormat = new Intl.DateTimeFormat('id-ID', { month: 'long', year: 'numeric', timeZone: 'UTC' });
// Averages of a week or a month, like 1,5 transactions an hour.
const countFormat = new Intl.NumberFormat('id-ID', { maximumFractionDigits: 1 });

export const PERIOD_LABELS: Record<Period, string> = {
    hari: 'Hari',
    minggu: 'Minggu',
    bulan: 'Bulan',
    tahun: 'Tahun',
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
    retur: 'Retur',
    retur_pemasok: 'Retur ke pemasok',
    batal_retur_pemasok: 'Batal retur pemasok',
};

export function formatDay(date: string): string {
    return dayFormat.format(new Date(date));
}

/** Like "27 Des 2026". */
export function formatShortDay(date: string): string {
    return shortDayFormat.format(new Date(date));
}

/** Like "Desember 2026". */
export function formatMonth(date: string): string {
    return monthFormat.format(new Date(date));
}

export function formatDays(first: string, last: string): string {
    return first === last ? formatDay(first) : shortDayFormat.formatRange(new Date(first), new Date(last));
}

/** Like "27 Des 2026" or "1–28 Nov 2026", short enough to sit under a figure. */
export function formatComparedDays(first: string, last: string): string {
    return first === last ? formatShortDay(first) : formatDays(first, last);
}

export function formatDuration(minutes: number): string {
    const hours = Math.floor(minutes / MINUTES_PER_HOUR);
    const rest = minutes % MINUTES_PER_HOUR;

    return hours > 0 ? `${hours} jam ${rest} menit` : `${rest} menit`;
}

/**
 * What was sold: money in, less bon paid off from earlier sales, plus new bon not paid yet. An order is
 * sold when picked up, so its deposit counts then rather than when paid.
 */
export function salesOf(payments: Payments): number {
    const moneyIn = payments.cash + payments.qris + payments.transfer;

    return moneyIn - payments.bon_paid + payments.bon - payments.deposits + payments.deposits_used;
}

/** Like "dari Bu Ani · oleh Iqbal" or "38 transaksi · oleh Rina". */
export function describeLine(line: StockLine): string {
    const parts = [
        line.transactions !== null && `${line.transactions} transaksi`,
        line.supplier_name !== null && supplierPhrase(line.kind, line.supplier_name),
        line.note,
        line.user_name !== null && `oleh ${line.user_name}`,
    ];

    return parts.filter(Boolean).join(' · ');
}

/** The supplier a stock note names, or else why it was made. A return to a supplier says both. */
export function describeNote(note: Pick<StockNote, 'kind' | 'supplier_name' | 'note'>): string | null {
    if (note.kind !== 'retur_pemasok') {
        return note.supplier_name ?? note.note;
    }

    const supplier = note.supplier_name !== null && supplierPhrase(note.kind, note.supplier_name);

    return [supplier, note.note].filter(Boolean).join(' · ');
}

/** "dari Bu Ani" for stock bought from a supplier, "ke Bu Ani" for fruit given back to them. */
function supplierPhrase(kind: MovementKind, supplierName: string): string {
    return `${kind === 'retur_pemasok' ? 'ke' : 'dari'} ${supplierName}`;
}

/** What rounding sale totals to Rp500 added to the products' sales, which belongs to no product. */
export function roundingOf(total: Earnings, products: Pick<ProductEarnings, 'sales'>[]): number {
    const productSales = products.reduce((sum, product) => sum + product.sales, 0);

    return total.sales - total.tax - productSales;
}

/** What a product sold and threw away, for a phone, where those columns don't fit. */
export function productQuantities(
    product: Pick<ProductEarnings, 'sell_by' | 'sold' | 'markdown_sold' | 'discarded_quantity'>,
): string {
    const sold = product.sold > 0 ? `${formatQuantity(product.sell_by, product.sold)} terjual` : 'Tidak terjual';
    const markdown = product.markdown_sold > 0 ? ` (${markdownSold(product)})` : '';
    if (product.discarded_quantity === 0) {
        return `${sold}${markdown}`;
    }

    return `${sold}${markdown}, ${formatQuantity(product.sell_by, product.discarded_quantity)} terbuang`;
}

/** Each hour per day that sold, so a week or a month reads like one usual day. Rupiah stay whole. */
export function hoursPerDay({ hours, open_days }: HourlySales): HourSales[] {
    return hours.map((hour) => ({
        hour: hour.hour,
        transactions: hour.transactions / open_days,
        sales: Math.round(hour.sales / open_days),
    }));
}

/** Like "08". */
export function formatHour(hour: number): string {
    return String(hour).padStart(2, '0');
}

/** Like "08.00–08.59". */
export function formatHourRange(hour: number): string {
    return `${formatHour(hour)}.00–${formatHour(hour)}.59`;
}

/** Like "3", or "1,5" for an average. */
export function formatCount(count: number): string {
    return countFormat.format(count);
}

/** Under a cashier's name where the columns don't fit, like "3 transaksi · 1 batal · 2 retur". */
export function cashierCounts(cashier: CashierSales): string {
    const counts = [
        `${cashier.transactions} transaksi`,
        cashier.voids > 0 && `${cashier.voids} batal`,
        cashier.returns > 0 && `${cashier.returns} retur`,
    ];

    return counts.filter((count) => count !== false).join(' · ');
}

/** How a cashier's drawers came out, short first. None when every counted drawer matched. */
export function drawerNotes(cashier: CashierSales): DrawerNote[] {
    const notes = [
        cashier.cash_short > 0 && { text: `Kurang ${formatRupiah(cashier.cash_short)}`, isShort: true },
        cashier.cash_over > 0 && { text: `Lebih ${formatRupiah(cashier.cash_over)}`, isShort: false },
        cashier.uncounted_shifts > 0 && { text: `${cashier.uncounted_shifts} shift belum dihitung`, isShort: false },
    ];

    return notes.filter((note) => note !== false);
}

/** The supplier's name, or what stands for stock entries typed before suppliers were kept. */
export function supplierLabel(purchases: SupplierPurchases): string {
    return purchases.supplier_name ?? NO_SUPPLIER;
}

/** Under a supplier's name where the columns don't fit, like "2 stok masuk · retur Rp30.000". */
export function purchaseCounts(purchases: SupplierPurchases): string {
    const counts = [
        `${purchases.entries} stok masuk`,
        purchases.returned > 0 && `retur ${formatRupiah(purchases.returned)}`,
    ];

    return counts.filter((count) => count !== false).join(' · ');
}

/** Every supplier added up, for the table's last row. */
export function purchaseTotals(rows: SupplierPurchases[]): PurchaseTotals {
    const totals: PurchaseTotals = { entries: 0, bought: 0, returned: 0, net: 0, unpaid: 0 };
    for (const row of rows) {
        totals.entries += row.entries;
        totals.bought += row.bought;
        totals.returned += row.returned;
        totals.net += row.net;
        totals.unpaid += row.unpaid;
    }

    return totals;
}

/** Like "1,5 kg obral". */
export function markdownSold(product: Pick<ProductEarnings, 'sell_by' | 'markdown_sold'>): string {
    return `${formatQuantity(product.sell_by, product.markdown_sold)} obral`;
}
