import { type LucideIcon, Minus, TrendingDown, TrendingUp } from 'lucide-react';

import { type Change, describeChange } from '@/lib/dashboard';

const CHANGE_STYLES: Record<'up' | 'down' | 'same', { icon: LucideIcon; color: string }> = {
    up: { icon: TrendingUp, color: 'text-pine' },
    down: { icon: TrendingDown, color: 'text-brick' },
    same: { icon: Minus, color: 'text-ink/60' },
};

interface Props {
    change: Change;
    /** What the figure is held against, like "kemarin" or "1–28 Nov 2026". */
    from: string;
    /** Shown when there was nothing then. */
    missing: string;
}

/** Up is always good here: more sales, more transactions, more profit. */
export default function ChangeLine({ change, from, missing }: Props) {
    if (change === null) {
        return <p className="mt-2 text-sm text-ink/50">{missing}</p>;
    }

    const { icon: Icon, color } = CHANGE_STYLES[change.direction];

    return (
        <p className={`mt-2 flex items-start gap-1.5 text-sm ${color}`}>
            <Icon size={16} aria-hidden className="mt-0.5 shrink-0" />
            <span>
                {describeChange(change)} <span className="whitespace-nowrap">{from}</span>
            </span>
        </p>
    );
}
