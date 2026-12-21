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

export function formatStoreTime(timestamp: string): string {
    return storeTimeFormat.format(new Date(timestamp));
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
