import { expect, test } from 'vite-plus/test';

import { lockWithPin, unlockWithPin } from '@/lib/pinLock';

test('only the right PIN opens the lock', async () => {
    const locked = await lockWithPin('kartu kasir', '482915');

    expect(await unlockWithPin(locked, '482915')).toBe('kartu kasir');
    expect(await unlockWithPin(locked, '482916')).toBeNull();
});

test('the same PIN never makes the same lock twice', async () => {
    const first = await lockWithPin('kartu kasir', '482915');
    const second = await lockWithPin('kartu kasir', '482915');

    expect(new Uint8Array(first.bytes)).not.toEqual(new Uint8Array(second.bytes));
});
