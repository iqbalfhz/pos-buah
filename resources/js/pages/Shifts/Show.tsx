import { Link } from '@inertiajs/react';
import type { ReactNode } from 'react';

import AppLayout from '@/layouts/AppLayout';
import { formatRupiah } from '@/lib/products';
import { formatStoreTime, SHIFT_LABELS } from '@/lib/shifts';
import type { Shift } from '@/types';

interface Props {
    shift: Shift;
    expected_cash: number;
    cash_difference: number | null;
}

export default function ShiftsShow({ shift, expected_cash, cash_difference }: Props) {
    return (
        <AppLayout title={SHIFT_LABELS[shift.kind]}>
            <h1 className="font-serif text-4xl">{SHIFT_LABELS[shift.kind]}</h1>

            {cash_difference !== null && <CashDifference amount={cash_difference} />}

            <dl className="mt-8 grid max-w-md grid-cols-[auto_1fr] gap-x-8 gap-y-3 text-sm">
                <Row label="Dibuka">{formatStoreTime(shift.opened_at)}</Row>
                <Row label="Ditutup">
                    {shift.closed_at === null ? 'Masih berjalan' : formatStoreTime(shift.closed_at)}
                </Row>
                <Row label="Uang awal">{formatRupiah(shift.opening_cash)}</Row>
                <Row label="Seharusnya di laci">{formatRupiah(expected_cash)}</Row>
                <Row label="Uang dihitung">
                    {shift.counted_cash === null ? 'Belum dihitung' : formatRupiah(shift.counted_cash)}
                </Row>
            </dl>
            <p className="mt-3 max-w-md text-sm text-ink/60">Seharusnya di laci = uang awal + penjualan tunai.</p>

            <Link
                href="/logout"
                method="post"
                as="button"
                className="mt-10 rounded-full bg-pine px-6 py-3 font-medium text-paper transition-colors hover:bg-pine/90"
            >
                Keluar
            </Link>
        </AppLayout>
    );
}

function CashDifference({ amount }: { amount: number }) {
    if (amount === 0) {
        return <p className="mt-6 font-serif text-3xl text-pine">Pas, tidak ada selisih.</p>;
    }

    const label = amount < 0 ? 'Kurang' : 'Lebih';
    const color = amount < 0 ? 'text-brick' : 'text-ink';

    return (
        <p className={`mt-6 font-serif text-3xl tabular-nums ${color}`}>
            {label} {formatRupiah(Math.abs(amount))}
        </p>
    );
}

function Row({ label, children }: { label: string; children: ReactNode }) {
    return (
        <>
            <dt className="text-ink/60">{label}</dt>
            <dd className="tabular-nums">{children}</dd>
        </>
    );
}
