import type { ReactNode } from 'react';

/** One line of a list of amounts that add up, inside a `<dl>`. */
export default function LedgerRow({ label, children }: { label: string; children: ReactNode }) {
    return (
        <div className="flex justify-between gap-4 py-1.5">
            <dt className="text-ink/60">{label}</dt>
            <dd>{children}</dd>
        </div>
    );
}
