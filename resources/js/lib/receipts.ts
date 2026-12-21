// Continues the server's receipt numbers while offline. src/actions/sales.rs builds the same number from
// the sale's time and sequence, so what's printed is what gets saved.
import { STORE_TIME_ZONE } from '@/lib/shifts';
import type { LastReceipt } from '@/types';

const SEQUENCE_DIGITS = 4;

const storeClock = new Intl.DateTimeFormat('en-GB', {
    year: 'numeric',
    month: '2-digit',
    day: '2-digit',
    hour: '2-digit',
    minute: '2-digit',
    hourCycle: 'h23',
    timeZone: STORE_TIME_ZONE,
});

export function storeDay(time: Date): string {
    const { year, month, day } = storeTimeParts(time);

    return `${year}-${month}-${day}`;
}

export function storeHour(time: Date): number {
    return Number(storeTimeParts(time).hour);
}

export function offlineReceiptNumber(time: Date, sequence: number): string {
    const { year, month, day, hour, minute } = storeTimeParts(time);

    return `${day}-${month}-${year.slice(-2)}-${hour}${minute}-OFF-${String(sequence).padStart(SEQUENCE_DIGITS, '0')}`;
}

/** Counts on from the highest number known that day, whether the server or this browser gave it. */
export function nextSequence(day: string, known: LastReceipt[]): number {
    const used = known.filter((last) => last.day === day).map((last) => last.sequence);

    return Math.max(0, ...used) + 1;
}

function storeTimeParts(time: Date): Record<string, string> {
    return Object.fromEntries(storeClock.formatToParts(time).map(({ type, value }) => [type, value]));
}
