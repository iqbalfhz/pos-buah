import type { ReactNode } from 'react';

interface Props {
    title: string;
    /** Sits at the right of the title, like a link to the full list. */
    action?: ReactNode;
    className?: string;
    children: ReactNode;
}

export default function Panel({ title, action, className = '', children }: Props) {
    return (
        <section className={`rounded-xl bg-white/70 p-5 ring-1 ring-ink/10 sm:p-6 ${className}`}>
            <div className="flex flex-wrap items-baseline justify-between gap-x-4 gap-y-2">
                <h2 className="font-serif text-2xl">{title}</h2>
                {action}
            </div>
            {children}
        </section>
    );
}
