import type { Payments, Period, StockNote } from '@/types';

const MINUTES_PER_HOUR = 60;

// Store days arrive as plain dates, which JavaScript reads as midnight UTC.
const dayFormat = new Intl.DateTimeFormat('id-ID', { dateStyle: 'full', timeZone: 'UTC' });
const shortDayFormat = new Intl.DateTimeFormat('id-ID', { dateStyle: 'medium', timeZone: 'UTC' });

export const PERIOD_LABELS: Record<Period, string> = {
    hari: 'Hari',
    minggu: 'Minggu',
    bulan: 'Bulan',
};

export const STOCK_NOTE_LABELS: Record<StockNote['kind'], string> = {
    masuk: 'Stok masuk',
    terbuang: 'Terbuang',
    packing: 'Packing',
    opname: 'Stok opname',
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
