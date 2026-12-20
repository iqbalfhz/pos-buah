import { Link, router } from '@inertiajs/react';
import { useEffect, useState } from 'react';

import type { CurrentShift } from '@/types';

const CLOCK_TICK_MS = 30_000;
const REMINDER_BEFORE_END_MS = 15 * 60_000;

/** Warns the cashier from 14.45, then reloads at 15.00 so the server can end Shift 1. */
export default function ShiftReminder({ shift }: { shift: CurrentShift }) {
    const [now, setNow] = useState(() => Date.now());
    const endsAt = shift.ends_at === null ? null : Date.parse(shift.ends_at);

    useEffect(() => {
        if (endsAt === null) {
            return;
        }

        const timer = setInterval(() => setNow(Date.now()), CLOCK_TICK_MS);

        return () => clearInterval(timer);
    }, [endsAt]);

    useEffect(() => {
        if (endsAt !== null && now >= endsAt) {
            router.reload();
        }
    }, [now, endsAt]);

    if (endsAt === null || now < endsAt - REMINDER_BEFORE_END_MS) {
        return null;
    }

    return (
        <p className="mb-6 rounded-md bg-brick/10 px-4 py-3 text-sm text-brick">
            Shift 1 berakhir jam 15.00 dan akun akan keluar otomatis.{' '}
            <Link href={`/shifts/${shift.id}/edit`} className="font-medium underline">
                Hitung laci dan tutup shift sekarang
            </Link>
        </p>
    );
}
