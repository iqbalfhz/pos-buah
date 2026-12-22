import type { ReactNode } from 'react';

interface Props {
    /** Like a button to add the first one. */
    action?: ReactNode;
    children: ReactNode;
}

export default function EmptyState({ action, children }: Props) {
    return (
        <div className="rounded-xl border border-dashed border-ink/20 px-6 py-12 text-center">
            <p className="text-ink/60">{children}</p>
            {action && <div className="mt-5 flex justify-center">{action}</div>}
        </div>
    );
}
