import type { ReactNode } from 'react';

type Tone = 'neutral' | 'danger' | 'good';

const TONES: Record<Tone, string> = {
    neutral: 'bg-ink/[0.07] text-ink/70',
    danger: 'bg-brick/10 text-brick',
    good: 'bg-pine/10 text-pine',
};

interface Props {
    tone?: Tone;
    title?: string;
    children: ReactNode;
}

export default function Badge({ tone = 'neutral', title, children }: Props) {
    return (
        <span
            title={title}
            className={`inline-flex items-center rounded-full px-2.5 py-0.5 text-xs font-medium whitespace-nowrap ${TONES[tone]}`}
        >
            {children}
        </span>
    );
}
