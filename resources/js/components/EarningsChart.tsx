import { useState } from 'react';

import { axisTicks, formatCompactRupiah } from '@/lib/dashboard';
import { formatRupiah } from '@/lib/products';
import { formatDay } from '@/lib/reports';
import type { DayEarnings } from '@/types';

const PLOT_HEIGHT_PX = 208;
const PERCENT = 100;

// Store days arrive as plain dates, which JavaScript reads as midnight UTC.
const weekdayFormat = new Intl.DateTimeFormat('id-ID', { weekday: 'short', timeZone: 'UTC' });
const dayOfMonthFormat = new Intl.DateTimeFormat('id-ID', { day: 'numeric', timeZone: 'UTC' });

const SERIES = [
    { key: 'sales', label: 'Penjualan', color: 'bg-chart-sales' },
    { key: 'profit', label: 'Laba', color: 'bg-chart-profit' },
] as const;

type View = 'grafik' | 'tabel';

/** Sales and profit side by side for each day, with a table for reading exact numbers. */
export default function EarningsChart({ days }: { days: DayEarnings[] }) {
    const [view, setView] = useState<View>('grafik');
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
                <div role="group" aria-label="Tampilan" className="flex rounded-full bg-ink/[0.06] p-1 text-xs">
                    {(['grafik', 'tabel'] as const).map((option) => (
                        <button
                            key={option}
                            type="button"
                            onClick={() => setView(option)}
                            aria-pressed={view === option}
                            className={`rounded-full px-3 py-1 font-medium capitalize transition-colors ${
                                view === option ? 'bg-ink text-paper' : 'text-ink/70 hover:text-ink'
                            }`}
                        >
                            {option}
                        </button>
                    ))}
                </div>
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
    const top = ticks[ticks.length - 1];
    const range = top - ticks[0];
    const fromTop = (amount: number) => ((top - amount) / range) * PERCENT;

    return (
        <div className="mt-6 flex gap-3">
            <div className="relative w-14 shrink-0" style={{ height: PLOT_HEIGHT_PX }} aria-hidden>
                {ticks.map((tick) => (
                    <span
                        key={tick}
                        className="absolute right-0 -translate-y-1/2 text-xs text-ink/50 tabular-nums"
                        style={{ top: `${fromTop(tick)}%` }}
                    >
                        {formatCompactRupiah(tick)}
                    </span>
                ))}
            </div>

            <div className="min-w-0 flex-1">
                <div className="relative" style={{ height: PLOT_HEIGHT_PX }}>
                    {ticks.map((tick) => (
                        <div
                            key={tick}
                            className={`absolute inset-x-0 border-t ${tick === 0 ? 'border-ink/30' : 'border-ink/10'}`}
                            style={{ top: `${fromTop(tick)}%` }}
                            aria-hidden
                        />
                    ))}

                    <ul className="absolute inset-0 grid grid-cols-7">
                        {days.map((day, index) => (
                            <li
                                key={day.date}
                                tabIndex={0}
                                aria-label={`${formatDay(day.date)}: penjualan ${formatRupiah(day.sales)}, laba ${formatRupiah(day.profit)}`}
                                onPointerEnter={() => setHovered(index)}
                                onPointerLeave={() => setHovered(null)}
                                onFocus={() => setHovered(index)}
                                onBlur={() => setHovered(null)}
                                className={`relative rounded-md outline-none focus-visible:ring-2 focus-visible:ring-pine/40 ${
                                    hovered === index ? 'bg-ink/[0.04]' : ''
                                }`}
                            >
                                <div className="absolute inset-0 flex justify-center gap-0.5">
                                    {SERIES.map((series) => (
                                        <Bar
                                            key={series.key}
                                            color={series.color}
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
                            </li>
                        ))}
                    </ul>
                </div>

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
            </div>
        </div>
    );
}

interface BarProps {
    color: string;
    /** Distance from the plot's top, in percent. */
    start: number;
    end: number;
    isNegative: boolean;
}

/** Grows from the zero line, rounded only at its far end. */
function Bar({ color, start, end, isNegative }: BarProps) {
    const corners = isNegative ? 'rounded-b-[4px]' : 'rounded-t-[4px]';

    return (
        <div className="relative h-full w-[min(1.5rem,32%)]">
            <div
                className={`absolute inset-x-0 ${color} ${corners}`}
                style={{ top: `${start}%`, bottom: `${PERCENT - end}%` }}
            />
        </div>
    );
}

type Align = 'left' | 'center' | 'right';

/** Keeps the tooltip of the first and last day inside the chart. */
function alignFor(index: number, count: number): Align {
    if (index === 0) {
        return 'left';
    }

    return index === count - 1 ? 'right' : 'center';
}

const ALIGN_CLASSES: Record<Align, string> = {
    left: 'left-0',
    center: 'left-1/2 -translate-x-1/2',
    right: 'right-0',
};

function Tooltip({ day, align }: { day: DayEarnings; align: Align }) {
    return (
        <div
            role="tooltip"
            className={`pointer-events-none absolute -top-2 z-10 w-44 -translate-y-full rounded-lg bg-ink px-3 py-2.5 text-xs text-paper shadow-lg ${ALIGN_CLASSES[align]}`}
        >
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
        </div>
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
