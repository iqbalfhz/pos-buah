import { useState } from 'react';

import {
    type Align,
    alignFor,
    Bar,
    type ChartView,
    Column,
    percentFromTop,
    Plot,
    TooltipBox,
    ViewToggle,
} from '@/components/ChartParts';
import { axisTicks, formatCompactRupiah } from '@/lib/dashboard';
import { formatRupiah } from '@/lib/products';
import { formatDay } from '@/lib/reports';
import type { DayEarnings } from '@/types';

// Two bars share a day.
const BAR_WIDTH = 'w-[min(1.5rem,32%)]';

// Store days arrive as plain dates, which JavaScript reads as midnight UTC.
const weekdayFormat = new Intl.DateTimeFormat('id-ID', { weekday: 'short', timeZone: 'UTC' });
const dayOfMonthFormat = new Intl.DateTimeFormat('id-ID', { day: 'numeric', timeZone: 'UTC' });

const SERIES = [
    { key: 'sales', label: 'Penjualan', color: 'bg-chart-sales' },
    { key: 'profit', label: 'Laba', color: 'bg-chart-profit' },
] as const;

/** Sales and profit side by side for each day, with a table for reading exact numbers. */
export default function EarningsChart({ days }: { days: DayEarnings[] }) {
    const [view, setView] = useState<ChartView>('grafik');
    const isEmpty = days.every((day) => day.sales === 0 && day.profit === 0);

    return (
        <div className="mt-4">
            <div className="flex flex-wrap items-center justify-between gap-3">
                <ul className={`flex gap-4 text-sm text-ink/70 ${view === 'tabel' ? 'invisible' : ''}`}>
                    {SERIES.map((series) => (
                        <li key={series.key} className="flex items-center gap-2">
                            <span className={`size-2.5 rounded-sm ${series.color}`} aria-hidden />
                            {series.label}
                        </li>
                    ))}
                </ul>
                <ViewToggle view={view} onChange={setView} />
            </div>

            {view === 'tabel' ? (
                <EarningsTable days={days} />
            ) : isEmpty ? (
                <p className="mt-6 text-sm text-ink/60">Belum ada penjualan dalam 7 hari terakhir.</p>
            ) : (
                <Chart days={days} />
            )}
        </div>
    );
}

function Chart({ days }: { days: DayEarnings[] }) {
    const [hovered, setHovered] = useState<number | null>(null);
    const amounts = days.flatMap((day) => [day.sales, day.profit]);
    const ticks = axisTicks(Math.min(0, ...amounts), Math.max(0, ...amounts));
    const fromTop = percentFromTop(ticks);

    const labels = (
        <ul className="mt-2 grid grid-cols-7 text-center text-xs text-ink/60" aria-hidden>
            {days.map((day, index) => (
                <li key={day.date} className={index === days.length - 1 ? 'font-semibold text-ink' : ''}>
                    {index === days.length - 1 ? (
                        <>
                            <span className="block">Hari</span>ini
                        </>
                    ) : (
                        <>
                            <span className="block">{weekdayFormat.format(new Date(day.date))}</span>
                            {dayOfMonthFormat.format(new Date(day.date))}
                        </>
                    )}
                </li>
            ))}
        </ul>
    );

    return (
        <Plot ticks={ticks} formatTick={formatCompactRupiah} labels={labels}>
            <ul className="absolute inset-0 grid grid-cols-7">
                {days.map((day, index) => (
                    <Column
                        key={day.date}
                        label={`${formatDay(day.date)}: penjualan ${formatRupiah(day.sales)}, laba ${formatRupiah(day.profit)}`}
                        isHovered={hovered === index}
                        onHoverChange={(isHovered) => setHovered(isHovered ? index : null)}
                    >
                        <div className="absolute inset-0 flex justify-center gap-0.5">
                            {SERIES.map((series) => (
                                <Bar
                                    key={series.key}
                                    color={series.color}
                                    width={BAR_WIDTH}
                                    start={fromTop(Math.max(0, day[series.key]))}
                                    end={fromTop(Math.min(0, day[series.key]))}
                                    isNegative={day[series.key] < 0}
                                />
                            ))}
                        </div>
                        {index === days.length - 1 && day.sales > 0 && (
                            <span
                                className="absolute left-1/2 -translate-x-full -translate-y-full pr-1 pb-1 text-xs font-medium whitespace-nowrap text-ink tabular-nums"
                                style={{ top: `${fromTop(day.sales)}%` }}
                            >
                                {formatCompactRupiah(day.sales)}
                            </span>
                        )}
                        {hovered === index && <Tooltip day={day} align={alignFor(index, days.length)} />}
                    </Column>
                ))}
            </ul>
        </Plot>
    );
}

function Tooltip({ day, align }: { day: DayEarnings; align: Align }) {
    return (
        <TooltipBox align={align}>
            <p className="text-paper/60">{formatDay(day.date)}</p>
            <dl className="mt-1.5 flex flex-col gap-1">
                {SERIES.map((series) => (
                    <div key={series.key} className="flex items-center gap-2">
                        <span className={`h-0.5 w-3 rounded-full ${series.color}`} aria-hidden />
                        <dt className="text-paper/70">{series.label}</dt>
                        <dd className="ml-auto font-semibold tabular-nums">{formatRupiah(day[series.key])}</dd>
                    </div>
                ))}
            </dl>
            <p className="mt-1.5 text-paper/60">{day.transactions} transaksi</p>
        </TooltipBox>
    );
}

function EarningsTable({ days }: { days: DayEarnings[] }) {
    return (
        <div className="mt-4 overflow-x-auto">
            <table className="w-full text-left text-sm whitespace-nowrap">
                <thead className="border-b border-ink/15 text-ink/60">
                    <tr>
                        <th className="py-2 pr-4 font-medium">Tanggal</th>
                        <th className="py-2 pr-4 text-right font-medium">Transaksi</th>
                        <th className="py-2 pr-4 text-right font-medium">Penjualan</th>
                        <th className="py-2 text-right font-medium">Laba</th>
                    </tr>
                </thead>
                <tbody>
                    {days.map((day) => (
                        <tr key={day.date} className="border-b border-ink/10 tabular-nums">
                            <td className="py-2.5 pr-4">{formatDay(day.date)}</td>
                            <td className="py-2.5 pr-4 text-right">{day.transactions}</td>
                            <td className="py-2.5 pr-4 text-right">{formatRupiah(day.sales)}</td>
                            <td className={`py-2.5 text-right ${day.profit < 0 ? 'text-brick' : ''}`}>
                                {formatRupiah(day.profit)}
                            </td>
                        </tr>
                    ))}
                </tbody>
            </table>
        </div>
    );
}
