import DateFilter from '@/components/DateFilter';
import LinkPills from '@/components/LinkPills';
import { PERIOD_LABELS } from '@/lib/reports';
import type { Period } from '@/types';

/** A year only where its numbers add up by month, like Laporan. */
const PERIODS: Period[] = ['hari', 'minggu', 'bulan'];

interface Props {
    /** The page that shows the picked range, like "/reports". */
    path: string;
    period: Period;
    date: string;
    periods?: Period[];
}

/** Picks a day, week, month, or year around a date. */
export default function PeriodPicker({ path, period, date, periods = PERIODS }: Props) {
    return (
        <>
            <LinkPills
                label="Rentang waktu"
                options={periods.map((option) => ({
                    href: `${path}?period=${option}&date=${date}`,
                    label: PERIOD_LABELS[option],
                    isCurrent: option === period,
                }))}
            />
            <DateFilter action={path} label="Tanggal" name="date" value={date} button="Tampilkan">
                <input type="hidden" name="period" value={period} />
            </DateFilter>
        </>
    );
}
