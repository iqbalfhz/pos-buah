import { Link } from '@inertiajs/react';

import DateFilter from '@/components/DateFilter';
import { PERIOD_LABELS } from '@/lib/reports';
import type { Period } from '@/types';

const PERIODS: Period[] = ['hari', 'minggu', 'bulan'];

interface Props {
    /** The page that shows the picked range, like "/reports". */
    path: string;
    period: Period;
    date: string;
}

/** Picks a day, week, or month around a date. */
export default function PeriodPicker({ path, period, date }: Props) {
    return (
        <>
            <nav aria-label="Rentang waktu" className="flex gap-1 rounded-full bg-ink/[0.06] p-1 text-sm">
                {PERIODS.map((option) => (
                    <Link
                        key={option}
                        href={`${path}?period=${option}&date=${date}`}
                        aria-current={option === period ? 'page' : undefined}
                        className={`rounded-full px-4 py-2 font-medium transition-colors ${
                            option === period ? 'bg-ink text-paper' : 'text-ink/70 hover:text-ink'
                        }`}
                    >
                        {PERIOD_LABELS[option]}
                    </Link>
                ))}
            </nav>
            <DateFilter action={path} label="Tanggal" name="date" value={date} button="Tampilkan">
                <input type="hidden" name="period" value={period} />
            </DateFilter>
        </>
    );
}
