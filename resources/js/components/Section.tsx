import type { ReactNode } from 'react';

interface Props {
    title: string;
    description?: string;
    /** Sits at the right of the title, like a link to the full list. */
    action?: ReactNode;
    children: ReactNode;
}

/** A titled part of a page, like a table with its heading. */
export default function Section({ title, description, action, children }: Props) {
    return (
        <section className="mt-12">
            <div className="mb-4 flex flex-wrap items-baseline justify-between gap-x-4 gap-y-2">
                <div>
                    <h2 className="font-serif text-2xl">{title}</h2>
                    {description && <p className="mt-1 text-sm text-ink/60">{description}</p>}
                </div>
                {action}
            </div>
            {children}
        </section>
    );
}
