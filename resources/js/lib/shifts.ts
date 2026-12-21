import type { ShiftKind } from '@/types';

export const STORE_TIME_ZONE = 'Asia/Jakarta';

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
