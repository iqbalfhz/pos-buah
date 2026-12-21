import { expect, test } from 'vite-plus/test';

import { endOfShift, shiftKindsAt } from '@/lib/offlineShifts';

const BEFORE_THREE = new Date('2026-12-21T07:59:59Z');
const AT_THREE = new Date('2026-12-21T08:00:00Z');

// The same choices as tests/shifts.rs.
test('shift choices follow the store clock', () => {
    expect(shiftKindsAt(BEFORE_THREE, 'karyawan')).toEqual(['shift_1']);
    expect(shiftKindsAt(BEFORE_THREE, 'pemilik')).toEqual(['reguler', 'shift_1']);
    expect(shiftKindsAt(AT_THREE, 'karyawan')).toEqual(['shift_2']);
    expect(shiftKindsAt(AT_THREE, 'pemilik')).toEqual(['reguler', 'shift_2']);
});

test('only Shift 1 ends on its own, at 15.00 WIB', () => {
    // 00.30 WIB, while it's still the day before in UTC.
    expect(endOfShift('shift_1', new Date('2026-12-20T17:30:00Z'))).toBe('2026-12-21T08:00:00.000Z');
    expect(endOfShift('shift_2', AT_THREE)).toBeNull();
    expect(endOfShift('reguler', BEFORE_THREE)).toBeNull();
});
