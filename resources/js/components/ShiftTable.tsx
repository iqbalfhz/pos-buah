import { Link } from '@inertiajs/react';

import Badge from '@/components/Badge';
import DataTable from '@/components/DataTable';
import EmptyState from '@/components/EmptyState';
import { formatRupiah } from '@/lib/products';
import { formatDuration } from '@/lib/reports';
import { formatStoreTime, SHIFT_LABELS } from '@/lib/shifts';
import type { ShiftSummary } from '@/types';

export default function ShiftTable({ shifts }: { shifts: ShiftSummary[] }) {
    if (shifts.length === 0) {
        return <EmptyState>Tidak ada shift.</EmptyState>;
    }

    return (
        <DataTable>
            <thead>
                <tr>
                    <th>Shift</th>
                    <th>Kasir</th>
                    <th>Laci</th>
                    <th>Lembur</th>
                    <th>Dibuka</th>
                    <th>Ditutup</th>
                    <th />
                </tr>
            </thead>
            <tbody>
                {shifts.map((shift) => (
                    <ShiftRow key={shift.id} shift={shift} />
                ))}
            </tbody>
        </DataTable>
    );
}

function ShiftRow({ shift }: { shift: ShiftSummary }) {
    return (
        <tr>
            <td>
                <span className="flex items-center gap-2 font-medium">
                    {SHIFT_LABELS[shift.kind]}
                    {shift.is_offline && (
                        <Badge title="Jamnya dari PC kasir, karena internet sedang putus">offline</Badge>
                    )}
                    {shift.needs_review && <Badge tone="danger">Perlu dicek</Badge>}
                    {shift.pay_refused && !shift.needs_review && <Badge>Tidak dibayar</Badge>}
                </span>
            </td>
            <td>{shift.cashier}</td>
            <td>
                <Drawer shift={shift} />
            </td>
            <td>
                <Overtime shift={shift} />
            </td>
            <td>{formatStoreTime(shift.opened_at)}</td>
            <td>{shift.closed_at === null ? '—' : formatStoreTime(shift.closed_at)}</td>
            <td className="text-right">
                <Link href={`/shifts/${shift.id}`} className="font-medium text-pine hover:underline">
                    Rincian
                </Link>
            </td>
        </tr>
    );
}

function Overtime({ shift }: { shift: ShiftSummary }) {
    if (!shift.overtime_minutes) {
        return '—';
    }

    const duration = formatDuration(shift.overtime_minutes);
    if (shift.overtime_waits) {
        return (
            <span className="flex flex-col items-start gap-1">
                {duration}
                <Badge tone="danger">Belum disetujui</Badge>
            </span>
        );
    }
    if (shift.overtime_approved === false) {
        return (
            <span className="flex flex-col items-start gap-1 text-ink/55">
                {duration}
                <Badge>Ditolak</Badge>
            </span>
        );
    }

    return duration;
}

function Drawer({ shift }: { shift: ShiftSummary }) {
    if (shift.is_uncounted) {
        return <Badge tone="danger">Belum dihitung</Badge>;
    }
    if (shift.cash_difference === null) {
        return <span className="text-ink/55">Masih berjalan</span>;
    }
    if (shift.cash_difference === 0) {
        return <Badge tone="good">Pas</Badge>;
    }

    return shift.cash_difference < 0 ? (
        <span className="font-medium text-brick">Kurang {formatRupiah(-shift.cash_difference)}</span>
    ) : (
        `Lebih ${formatRupiah(shift.cash_difference)}`
    );
}
