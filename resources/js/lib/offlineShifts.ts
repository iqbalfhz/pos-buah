// Opens and closes shifts without a connection. The rules match src/models/shift.rs, which checks them again.
import { CASHIER, OFFLINE_SHIFTS, readAll, useStored, write } from '@/lib/database';
import { KNOWN_SHIFT } from '@/lib/offlineCashier';
import { storeDay, storeHour } from '@/lib/receipts';
import { cashTotal } from '@/lib/shifts';
import type { CashCount, KnownShift, OfflineShift, OpenLogin, Role, ShiftKind } from '@/types';

const SHIFT_CHANGE_HOUR = 15;
const STORE_UTC_OFFSET = '+07:00';

/** Shift 1 before 15.00, Shift 2 from then on. Only pemilik may also pick Reguler. */
export function shiftKindsAt(time: Date, role: Role): ShiftKind[] {
    const byClock = storeHour(time) < SHIFT_CHANGE_HOUR ? 'shift_1' : 'shift_2';

    return role === 'pemilik' ? ['reguler', byClock] : [byClock];
}

/** Shift 1 ends at 15.00 on the day it opened. Other shifts end when the cashier closes them. */
export function endOfShift(kind: ShiftKind, openedAt: Date): string | null {
    if (kind !== 'shift_1') {
        return null;
    }

    return new Date(`${storeDay(openedAt)}T${SHIFT_CHANGE_HOUR}:00:00${STORE_UTC_OFFSET}`).toISOString();
}

export function useOfflineShifts(): OfflineShift[] {
    return useStored(allOfflineShifts) ?? [];
}

export async function allOfflineShifts(): Promise<OfflineShift[]> {
    const kept = await readAll<OfflineShift>(OFFLINE_SHIFTS);

    return kept.sort((first, second) => first.opened_at.localeCompare(second.opened_at));
}

/** Takes over the drawer from whichever shift this PC knew. */
export async function openShift(
    cashier: OpenLogin,
    kind: ShiftKind,
    openingCash: number,
    openedAt: Date,
): Promise<void> {
    const shift = {
        uuid: crypto.randomUUID(),
        kind,
        opening_cash: openingCash,
        opened_at: openedAt.toISOString(),
    };
    const known: KnownShift = { ...shift, user_id: cashier.user_id, ends_at: endOfShift(kind, openedAt) };
    const waiting: OfflineShift = {
        ...shift,
        offline_pass: cashier.offline_pass,
        closed_at: null,
        counted_cash: null,
        rejection: null,
    };

    await write([CASHIER, OFFLINE_SHIFTS], (transaction) => {
        transaction.objectStore(CASHIER).put(known, KNOWN_SHIFT);
        transaction.objectStore(OFFLINE_SHIFTS).put(waiting);
    });
}

export async function closeShift(cashier: OpenLogin, shift: KnownShift, count: CashCount): Promise<void> {
    const waiting: OfflineShift = {
        uuid: shift.uuid,
        kind: shift.kind,
        opening_cash: shift.opening_cash,
        opened_at: shift.opened_at,
        offline_pass: cashier.offline_pass,
        closed_at: new Date().toISOString(),
        counted_cash: cashTotal(count),
        cash_count: count,
        rejection: null,
    };

    await write([CASHIER, OFFLINE_SHIFTS], (transaction) => {
        transaction.objectStore(CASHIER).delete(KNOWN_SHIFT);
        transaction.objectStore(OFFLINE_SHIFTS).put(waiting);
    });
}
