import type { ReactNode } from 'react';

const PLOT_HEIGHT_PX = 208;
const PERCENT = 100;

export type ChartView = 'grafik' | 'tabel';

/** Swaps a chart for the table of its numbers. */
export function ViewToggle({ view, onChange }: { view: ChartView; onChange: (view: ChartView) => void }) {
    return (
        <div role="group" aria-label="Tampilan" className="flex rounded-full bg-ink/[0.06] p-1 text-xs">
            {(['grafik', 'tabel'] as const).map((option) => (
                <button
                    key={option}
                    type="button"
                    onClick={() => onChange(option)}
                    aria-pressed={view === option}
                    className={`rounded-full px-3 py-1 font-medium capitalize transition-colors ${
                        view === option ? 'bg-ink text-paper' : 'text-ink/70 hover:text-ink'
                    }`}
                >
                    {option}
                </button>
            ))}
        </div>
    );
}

/** Where an amount sits on a plot framed by `ticks`, in percent from its top. */
export function percentFromTop(ticks: number[]): (amount: number) => number {
    const top = ticks[ticks.length - 1];
    const range = top - ticks[0];

    return (amount) => ((top - amount) / range) * PERCENT;
}

interface PlotProps {
    ticks: number[];
    formatTick: (tick: number) => string;
    /** The columns, laid over the grid lines. */
    children: ReactNode;
    /** Under the plot, one per column. */
    labels: ReactNode;
}

/** Axis labels on the left and grid lines behind the columns, with a darker line at zero. */
export function Plot({ ticks, formatTick, children, labels }: PlotProps) {
    const fromTop = percentFromTop(ticks);

    return (
        <div className="mt-6 flex gap-3">
            <div className="relative w-14 shrink-0" style={{ height: PLOT_HEIGHT_PX }} aria-hidden>
                {ticks.map((tick) => (
                    <span
                        key={tick}
                        className="absolute right-0 -translate-y-1/2 text-xs text-ink/50 tabular-nums"
                        style={{ top: `${fromTop(tick)}%` }}
                    >
                        {formatTick(tick)}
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
                    {children}
                </div>
                {labels}
            </div>
        </div>
    );
}

interface ColumnProps {
    /** What a screen reader says for the whole column. */
    label: string;
    isHovered: boolean;
    onHoverChange: (isHovered: boolean) => void;
    children: ReactNode;
}

/** One column of a plot, which shows its tooltip on pointer or keyboard focus. */
export function Column({ label, isHovered, onHoverChange, children }: ColumnProps) {
    return (
        <li
            tabIndex={0}
            aria-label={label}
            onPointerEnter={() => onHoverChange(true)}
            onPointerLeave={() => onHoverChange(false)}
            onFocus={() => onHoverChange(true)}
            onBlur={() => onHoverChange(false)}
            className={`relative rounded-md outline-none focus-visible:ring-2 focus-visible:ring-pine/40 ${
                isHovered ? 'bg-ink/[0.04]' : ''
            }`}
        >
            {children}
        </li>
    );
}

interface BarProps {
    color: string;
    /** Like `w-[min(1.5rem,32%)]`, for the share of its column. */
    width: string;
    /** Distance from the plot's top, in percent. */
    start: number;
    end: number;
    isNegative: boolean;
}

/** Grows from the zero line, rounded only at its far end. */
export function Bar({ color, width, start, end, isNegative }: BarProps) {
    const corners = isNegative ? 'rounded-b-[4px]' : 'rounded-t-[4px]';

    return (
        <div className={`relative h-full ${width}`}>
            <div
                className={`absolute inset-x-0 ${color} ${corners}`}
                style={{ top: `${start}%`, bottom: `${PERCENT - end}%` }}
            />
        </div>
    );
}

export type Align = 'left' | 'center' | 'right';

/** Keeps the tooltip of the first and last column inside the chart. */
export function alignFor(index: number, count: number): Align {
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

export function TooltipBox({ align, children }: { align: Align; children: ReactNode }) {
    return (
        <div
            role="tooltip"
            className={`pointer-events-none absolute -top-2 z-10 w-44 -translate-y-full rounded-lg bg-ink px-3 py-2.5 text-xs text-paper shadow-lg ${ALIGN_CLASSES[align]}`}
        >
            {children}
        </div>
    );
}
