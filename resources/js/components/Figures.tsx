import type { ReactNode } from 'react';

interface FigureRowProps {
    label: string;
    className?: string;
    /** A hero figure, two figures, and one more column, like the money taken in. */
    children: ReactNode;
}

/** The headline numbers of a period, side by side from `md` up. */
export function FigureRow({ label, className = '', children }: FigureRowProps) {
    return (
        <section
            aria-label={label}
            className={`grid gap-6 border-y border-ink/10 py-6 md:grid-cols-[minmax(0,1.6fr)_minmax(0,1fr)_minmax(0,1fr)_minmax(0,1.2fr)] md:gap-0 md:divide-x md:divide-ink/10 ${className}`}
        >
            {children}
        </section>
    );
}

interface FigureProps {
    label: string;
    value?: string;
    isHero?: boolean;
    isLoss?: boolean;
    children?: ReactNode;
}

export function Figure({ label, value, isHero = false, isLoss = false, children }: FigureProps) {
    return (
        <div className="md:px-6 md:first:pl-0 md:last:pr-0">
            <p className="text-sm text-ink/60">{label}</p>
            {value !== undefined && (
                <p
                    className={`mt-1 font-semibold tracking-tight ${isHero ? 'text-5xl' : 'text-3xl'} ${isLoss ? 'text-brick' : ''}`}
                >
                    {value}
                </p>
            )}
            {children}
        </div>
    );
}
