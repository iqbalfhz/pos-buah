import { useEffect, useState } from 'react';

import type { ShiftKind } from '@/types';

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
