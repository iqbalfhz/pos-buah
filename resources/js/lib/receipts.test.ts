import { expect, test } from 'vite-plus/test';

import { nextSequence, offlineReceiptNumber, storeDay } from '@/lib/receipts';

// The same number as tests/offline_sales.rs.
test('offline receipts are numbered by the store clock', () => {
    expect(offlineReceiptNumber(new Date('2026-12-21T03:30:59Z'), 4)).toBe('21-12-26-1030-OFF-0004');
});

test('a store day starts at midnight in WIB', () => {
    expect(storeDay(new Date('2026-12-21T16:59:59Z'))).toBe('2026-12-21');
    expect(storeDay(new Date('2026-12-21T17:00:00Z'))).toBe('2026-12-22');
    expect(offlineReceiptNumber(new Date('2026-12-21T17:05:00Z'), 1)).toBe('22-12-26-0005-OFF-0001');
});

test('the sequence counts on from the highest number of that day', () => {
    const server = { day: '2026-12-21', sequence: 3 };
    const browser = { day: '2026-12-21', sequence: 5 };

    expect(nextSequence('2026-12-21', [server])).toBe(4);
    expect(nextSequence('2026-12-21', [server, browser])).toBe(6);
    expect(nextSequence('2026-12-22', [server, browser])).toBe(1);
});
