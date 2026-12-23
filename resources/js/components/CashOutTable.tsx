import { Link } from '@inertiajs/react';

import Badge from '@/components/Badge';
import DataTable from '@/components/DataTable';
import { CASH_OUT_LABELS } from '@/lib/cashOuts';
import { formatRupiah } from '@/lib/products';
import { formatStoreTime } from '@/lib/shifts';
import type { CashOutEntry } from '@/types';

const WIDE_ONLY = 'hidden sm:table-cell';

/** Money taken out of the drawer. Cancelled ones stay on the list, faded, so nothing disappears quietly. */
export default function CashOutTable({ cashOuts }: { cashOuts: CashOutEntry[] }) {
    return (
        <DataTable>
            <thead>
                <tr>
                    <th>Keterangan</th>
                    <th className={WIDE_ONLY}>Jenis</th>
                    <th className={WIDE_ONLY}>Dicatat</th>
                    <th className="text-right">Jumlah</th>
                </tr>
            </thead>
            <tbody>
                {cashOuts.map((cashOut) => (
                    <CashOutRow key={cashOut.id} cashOut={cashOut} />
                ))}
            </tbody>
        </DataTable>
    );
}

function CashOutRow({ cashOut }: { cashOut: CashOutEntry }) {
    const isCancelled = cashOut.cancelled_at !== null;
    const recorded = `${cashOut.user_name}, ${formatStoreTime(cashOut.created_at)}`;

    return (
        <tr className={isCancelled ? 'text-ink/45' : ''}>
            <td className="whitespace-normal">
                <span className="flex flex-wrap items-center gap-2">
                    <Link href={`/cash-outs/${cashOut.id}`} className="font-medium text-pine hover:underline">
                        {cashOut.note}
                    </Link>
                    {isCancelled && <Badge tone="danger">Dibatalkan</Badge>}
                </span>
                <span className="block text-ink/60 sm:hidden">
                    {CASH_OUT_LABELS[cashOut.kind]}, {recorded}
                </span>
            </td>
            <td className={WIDE_ONLY}>{CASH_OUT_LABELS[cashOut.kind]}</td>
            <td className={WIDE_ONLY}>{recorded}</td>
            <td className={`text-right ${isCancelled ? 'line-through' : ''}`}>{formatRupiah(cashOut.amount)}</td>
        </tr>
    );
}
