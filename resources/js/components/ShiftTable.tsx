import { Link } from '@inertiajs/react';

import { formatRupiah } from '@/lib/products';
import { formatDuration } from '@/lib/reports';
import { formatStoreTime, SHIFT_LABELS } from '@/lib/shifts';
import type { ShiftSummary } from '@/types';

export default function ShiftTable({ shifts }: { shifts: ShiftSummary[] }) {
    if (shifts.length === 0) {
        return <p className="mt-3 text-sm text-ink/60">Tidak ada shift.</p>;
    }

    return (
        <div className="mt-3 overflow-x-auto">
            <table className="w-full text-left text-sm whitespace-nowrap">
                <thead className="border-b border-ink/15 text-ink/60">
                    <tr>
                        <th className="py-2 pr-4 font-medium">Shift</th>
                        <th className="py-2 pr-4 font-medium">Kasir</th>
                        <th className="py-2 pr-4 font-medium">Laci</th>
                        <th className="py-2 pr-4 font-medium">Lembur</th>
                        <th className="py-2 pr-4 font-medium">Dibuka</th>
                        <th className="py-2 pr-4 font-medium">Ditutup</th>
                        <th className="py-2" />
                    </tr>
                </thead>
                <tbody>
                    {shifts.map((shift) => (
                        <ShiftRow key={shift.id} shift={shift} />
                    ))}
                </tbody>
            </table>
        </div>
    );
}

function ShiftRow({ shift }: { shift: ShiftSummary }) {
    return (
        <tr className="border-b border-ink/10 tabular-nums">
            <td className="py-3 pr-4 font-medium">
                {SHIFT_LABELS[shift.kind]}
                {shift.is_offline && (
                    <span
                        title="Jamnya dari PC kasir, karena internet sedang putus"
                        className="ml-2 rounded-full bg-ink/10 px-2 py-0.5 text-xs font-normal text-ink/70"
                    >
                        offline
                    </span>
                )}
            </td>
            <td className="py-3 pr-4">{shift.cashier}</td>
            <td className="py-3 pr-4">
                <Drawer shift={shift} />
            </td>
            <td className="py-3 pr-4">{shift.overtime_minutes ? formatDuration(shift.overtime_minutes) : '—'}</td>
            <td className="py-3 pr-4">{formatStoreTime(shift.opened_at)}</td>
            <td className="py-3 pr-4">{shift.closed_at === null ? '—' : formatStoreTime(shift.closed_at)}</td>
            <td className="py-3 text-right">
                <Link href={`/shifts/${shift.id}`} className="font-medium text-pine hover:underline">
                    Rincian
                </Link>
            </td>
        </tr>
    );
}

function Drawer({ shift }: { shift: ShiftSummary }) {
    if (shift.is_uncounted) {
        return <span className="rounded-full bg-brick/10 px-2 py-0.5 text-xs text-brick">Belum dihitung</span>;
    }
    if (shift.cash_difference === null) {
        return 'Masih berjalan';
    }
    if (shift.cash_difference === 0) {
        return 'Pas';
    }

    return shift.cash_difference < 0 ? (
        <span className="text-brick">Kurang {formatRupiah(-shift.cash_difference)}</span>
    ) : (
        `Lebih ${formatRupiah(shift.cash_difference)}`
    );
}
