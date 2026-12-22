import type { ReactNode } from 'react';

/** A table on a card. Rows are `<tr>`s in a `<tbody>`, and numbers get `text-right`. */
export default function DataTable({ children }: { children: ReactNode }) {
    return (
        <div className="overflow-x-auto rounded-xl bg-white/70 ring-1 ring-ink/10">
            <table className="w-full text-left text-sm whitespace-nowrap tabular-nums [&_tbody_tr]:border-t [&_tbody_tr]:border-ink/10 [&_td]:px-4 [&_td]:py-3 [&_th]:px-4 [&_th]:py-3 [&_th]:text-[13px] [&_th]:font-medium [&_th]:text-ink/55">
                {children}
            </table>
        </div>
    );
}
