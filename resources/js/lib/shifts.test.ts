import { describe, expect, test } from 'vite-plus/test';

import { formatStoreClock, formatStoreTime, formatStoreTimes } from '@/lib/shifts';

describe('formatStoreTimes', () => {
    test('shows one time for changes in the same minute', () => {
        expect(formatStoreTimes('2026-12-22T09:56:05Z', '2026-12-22T09:56:48Z')).toBe(
            formatStoreTime('2026-12-22T09:56:05Z'),
        );
    });

    test('ends a longer range with the clock only', () => {
        expect(formatStoreTimes('2026-12-22T03:02:00Z', '2026-12-22T09:45:00Z')).toBe(
            `${formatStoreTime('2026-12-22T03:02:00Z')}–${formatStoreClock('2026-12-22T09:45:00Z')}`,
        );
    });
});
