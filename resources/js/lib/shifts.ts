import { useEffect, useState } from 'react';

import { formatRupiah } from '@/lib/products';
import type { CashCount, ShiftDrawer, ShiftKind, ShiftSales } from '@/types';

export const STORE_TIME_ZONE = 'Asia/Jakarta';
const CLOCK_TICK_MS = 30_000;

const storeTimeFormat = new Intl.DateTimeFormat('id-ID', {
    dateStyle: 'medium',
    timeStyle: 'short',
    timeZone: STORE_TIME_ZONE,
});

export const SHIFT_LABELS: Record<ShiftKind, string> = {
    reguler: 'Reguler',
    shift_1: 'Shift 1',
    shift_2: 'Shift 2',
};

const storeClockFormat = new Intl.DateTimeFormat('id-ID', { timeStyle: 'short', timeZone: STORE_TIME_ZONE });
const storeDateFormat = new Intl.DateTimeFormat('id-ID', { dateStyle: 'full', timeZone: STORE_TIME_ZONE });
const storeDayFormat = new Intl.DateTimeFormat('id-ID', { dateStyle: 'medium', timeZone: STORE_TIME_ZONE });

export function formatStoreTime(timestamp: string): string {
    return storeTimeFormat.format(new Date(timestamp));
}

/** Like "14.02". */
export function formatStoreClock(timestamp: string): string {
    return storeClockFormat.format(new Date(timestamp));
}

/** Like "Selasa, 22 Desember 2026". */
export function formatStoreDate(time: number): string {
    return storeDateFormat.format(time);
}

/** Like "22 Des 2026". */
export function formatStoreDay(time: string | number): string {
    return storeDayFormat.format(new Date(time));
}

/** The current time in ms, for rules that depend on the clock while a page stays open. */
export function useNow(): number {
    const [now, setNow] = useState(() => Date.now());

    useEffect(() => {
        const timer = setInterval(() => setNow(Date.now()), CLOCK_TICK_MS);

        return () => clearInterval(timer);
    }, []);

    return now;
}

/** Only Shift 1 has a set end. */
export function hasShiftEnded(shift: { ends_at: string | null }, now: number): boolean {
    return shift.ends_at !== null && now >= Date.parse(shift.ends_at);
}

/** Like "22 Des 2026, 10.02", or "22 Des 2026, 10.02–16.45" for changes added up over one day. */
export function formatStoreTimes(first: string, last: string): string {
    const end = formatStoreClock(last);

    return formatStoreClock(first) === end ? formatStoreTime(first) : `${formatStoreTime(first)}–${end}`;
}

export interface ReceiptLine {
    label: string;
    amount: number;
}

/** A shift receipt's drawer: its opening cash and cash sales, then only the money that moved in or out. */
export function drawerLines(openingCash: number, sales: ShiftSales, drawer: ShiftDrawer): ReceiptLine[] {
    const moves = [
        { label: 'Pelunasan bon', amount: drawer.debt_payments },
        { label: 'DP pesanan', amount: drawer.deposits },
        { label: 'Retur pemasok', amount: drawer.refunded_by_suppliers },
        { label: 'Kas keluar', amount: -drawer.cash_taken_out },
        { label: 'Bayar pemasok', amount: -drawer.paid_to_suppliers },
        { label: 'DP dikembalikan', amount: -drawer.refunded_deposits },
        { label: 'Uang retur', amount: -drawer.refunded_returns },
        { label: 'Kasbon', amount: -drawer.advances },
    ];

    return [
        { label: 'Uang awal', amount: openingCash },
        { label: 'Penjualan tunai', amount: sales.cash },
        ...moves.filter((move) => move.amount !== 0),
    ];
}

/** Rupiah notes and coins a drawer may hold, the same as the server knows. */
export const DENOMINATIONS = [100_000, 50_000, 20_000, 10_000, 5_000, 2_000, 1_000, 500, 200, 100];

/** Every note and coin with the pieces typed for it, an empty field as none. */
export function cashCount(typed: Record<number, string>): CashCount {
    return Object.fromEntries(DENOMINATIONS.map((value) => [value, Number(typed[value] || 0)]));
}

export function cashTotal(count: CashCount): number {
    return Object.entries(count).reduce((total, [value, pieces]) => total + Number(value) * pieces, 0);
}

/** Like "5 × Rp100.000", the biggest first, leaving out what the drawer held none of. */
export function cashCountLines(count: CashCount): ReceiptLine[] {
    return Object.entries(count)
        .map(([value, pieces]) => ({ value: Number(value), pieces }))
        .filter(({ pieces }) => pieces > 0)
        .sort((first, second) => second.value - first.value)
        .map(({ value, pieces }) => ({ label: `${pieces} × ${formatRupiah(value)}`, amount: value * pieces }));
}

/** Like "Kurang Rp2.000", or "Belum dihitung" when nobody counted the drawer. */
export function describeCashDifference(difference: number | null): string {
    if (difference === null) {
        return 'Belum dihitung';
    }
    if (difference === 0) {
        return 'Pas';
    }

    return difference < 0 ? `Kurang ${formatRupiah(-difference)}` : `Lebih ${formatRupiah(difference)}`;
}
