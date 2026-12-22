import DateFilter from '@/components/DateFilter';
import LinkPills from '@/components/LinkPills';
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
            <LinkPills
                label="Rentang waktu"
                options={PERIODS.map((option) => ({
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
