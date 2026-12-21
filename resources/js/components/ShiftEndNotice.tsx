import type { ReactNode } from 'react';

import type { CurrentShift } from '@/types';

const REMINDER_BEFORE_END_MS = 15 * 60_000;

interface Props {
    shift: Pick<CurrentShift, 'ends_at'>;
    now: number;
    /** Leads to counting the drawer. */
    children: ReactNode;
}

/** Warns the cashier from 14.45 that Shift 1 is about to end. */
export default function ShiftEndNotice({ shift, now, children }: Props) {
    if (shift.ends_at === null || now < Date.parse(shift.ends_at) - REMINDER_BEFORE_END_MS) {
        return null;
    }

    return (
        <p className="mb-6 rounded-md bg-brick/10 px-4 py-3 text-sm text-brick">
            Shift 1 berakhir jam 15.00 dan akun akan keluar otomatis. {children}
        </p>
    );
}
