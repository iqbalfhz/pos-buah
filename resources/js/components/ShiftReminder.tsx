import { Link, router } from '@inertiajs/react';
import { useEffect } from 'react';

import ShiftEndNotice from '@/components/ShiftEndNotice';
import { useOfflineLogins } from '@/lib/offlineCashier';
import { hasShiftEnded, useNow } from '@/lib/shifts';
import type { CurrentShift } from '@/types';

/** Warns the cashier from 14.45, then reloads at 15.00 so the server can end Shift 1. */
export default function ShiftReminder({ shift }: { shift: CurrentShift }) {
    const now = useNow();
    const canLogInOffline = (useOfflineLogins() ?? []).length > 0;

    useEffect(() => {
        if (!hasShiftEnded(shift, now)) {
            return;
        }

        router.reload({
            onNetworkError: () => {
                if (canLogInOffline) {
                    window.location.assign('/offline-sales/create');
                }

                return false;
            },
        });
    }, [now, shift, canLogInOffline]);

    return (
        <ShiftEndNotice shift={shift} now={now}>
            <Link href={`/shifts/${shift.id}/edit`} className="font-medium underline">
                Hitung laci dan tutup shift sekarang
            </Link>
        </ShiftEndNotice>
    );
}
