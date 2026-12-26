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
import { axisTicks } from '@/lib/dashboard';
import { formatRupiah } from '@/lib/products';
import { formatCount, formatHour, formatHourRange, hoursPerDay } from '@/lib/reports';
import type { HourlySales, HourSales } from '@/types';

// One bar per hour, so it takes more of its column.
const BAR_WIDTH = 'w-[min(1.5rem,64%)]';

interface Props {
    /** With at least one hour that sold. */
    hourly: HourlySales;
    /** A week or a month, shown per day that sold. */
    isAverage: boolean;
}

/** Transactions in each hour as bars, the busiest one labelled, with a table for reading exact numbers. */
export default function HourlyChart({ hourly, isAverage }: Props) {
    const [view, setView] = useState<ChartView>('grafik');
    const hours = hoursPerDay(hourly);
    const unit = isAverage ? 'transaksi per hari' : 'transaksi';

    return (
        <div>
            <div className="flex justify-end">
                <ViewToggle view={view} onChange={setView} />
            </div>
            {view === 'tabel' ? <HourTable hours={hours} /> : <Chart hours={hours} unit={unit} />}
        </div>
    );
}

function Chart({ hours, unit }: { hours: HourSales[]; unit: string }) {
    const [hovered, setHovered] = useState<number | null>(null);
    const busiest = hours.reduce((best, hour) => (hour.transactions > best.transactions ? hour : best));
    const ticks = axisTicks(0, busiest.transactions);
    const fromTop = percentFromTop(ticks);
    const columns = { gridTemplateColumns: `repeat(${hours.length}, minmax(0, 1fr))` };

    const labels = (
        <ul className="mt-2 grid text-center text-xs text-ink/60 tabular-nums" style={columns} aria-hidden>
            {hours.map((hour) => (
                <li key={hour.hour} className={hour === busiest ? 'font-semibold text-ink' : ''}>
                    {formatHour(hour.hour)}
                </li>
            ))}
        </ul>
    );

    return (
        <Plot ticks={ticks} formatTick={formatCount} labels={labels}>
            <ul className="absolute inset-0 grid" style={columns}>
                {hours.map((hour, index) => (
                    <Column
                        key={hour.hour}
                        label={`${formatHourRange(hour.hour)}: ${formatCount(hour.transactions)} ${unit}, penjualan ${formatRupiah(hour.sales)}`}
                        isHovered={hovered === index}
                        onHoverChange={(isHovered) => setHovered(isHovered ? index : null)}
                    >
                        <div className="absolute inset-0 flex justify-center">
                            <Bar
                                color="bg-chart-sales"
                                width={BAR_WIDTH}
                                start={fromTop(hour.transactions)}
                                end={fromTop(0)}
                                isNegative={false}
                            />
                        </div>
                        {hour === busiest && (
                            <span
                                className="absolute left-1/2 -translate-x-1/2 -translate-y-full pb-1 text-xs font-medium text-ink tabular-nums"
                                style={{ top: `${fromTop(hour.transactions)}%` }}
                            >
                                {formatCount(hour.transactions)}
                            </span>
                        )}
                        {hovered === index && <Tooltip hour={hour} unit={unit} align={alignFor(index, hours.length)} />}
                    </Column>
                ))}
            </ul>
        </Plot>
    );
}

function Tooltip({ hour, unit, align }: { hour: HourSales; unit: string; align: Align }) {
    return (
        <TooltipBox align={align}>
            <p className="text-paper/60">{formatHourRange(hour.hour)}</p>
            <p className="mt-1.5 font-semibold tabular-nums">
                {formatCount(hour.transactions)} {unit}
            </p>
            <p className="mt-1 text-paper/70 tabular-nums">Penjualan {formatRupiah(hour.sales)}</p>
        </TooltipBox>
    );
}

function HourTable({ hours }: { hours: HourSales[] }) {
    return (
        <div className="mt-4 overflow-x-auto">
            <table className="w-full text-left text-sm whitespace-nowrap">
                <thead className="border-b border-ink/15 text-ink/60">
                    <tr>
                        <th className="py-2 pr-4 font-medium">Jam</th>
                        <th className="py-2 pr-4 text-right font-medium">Transaksi</th>
                        <th className="py-2 text-right font-medium">Penjualan</th>
                    </tr>
                </thead>
                <tbody>
                    {hours.map((hour) => (
                        <tr key={hour.hour} className="border-b border-ink/10 tabular-nums">
                            <td className="py-2.5 pr-4">{formatHourRange(hour.hour)}</td>
                            <td className="py-2.5 pr-4 text-right">{formatCount(hour.transactions)}</td>
                            <td className="py-2.5 text-right">{formatRupiah(hour.sales)}</td>
                        </tr>
                    ))}
                </tbody>
            </table>
        </div>
    );
}
