import { Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import PageHeader from '@/components/PageHeader';
import Panel from '@/components/Panel';
import AppLayout from '@/layouts/AppLayout';
import { buttonClass } from '@/lib/buttons';
import { formatRupiah } from '@/lib/products';
import { formatStoreTime, SHIFT_LABELS } from '@/lib/shifts';
import type { SharedProps, Shift, User } from '@/types';

interface Props {
    /** The shared `shift` is the user's open one, maybe another. */
    shown_shift: Shift;
    expected_cash: number;
    cash_difference: number | null;
}

export default function ShiftsShow({ shown_shift: shift, expected_cash, cash_difference }: Props) {
    const { user } = usePage<SharedProps & { user: User }>().props;

    return (
        <AppLayout title={SHIFT_LABELS[shift.kind]}>
            <PageHeader
                title={SHIFT_LABELS[shift.kind]}
                description={`Dibuka ${formatStoreTime(shift.opened_at)}`}
                back={user.role === 'pemilik' ? { href: '/reports', label: 'Laporan' } : undefined}
            />

            <Panel title="Uang laci" className="max-w-md">
                <CashDifference amount={cash_difference} />

                <dl className="mt-6 grid grid-cols-[auto_1fr] gap-x-8 gap-y-3 border-t border-ink/10 pt-5 text-sm">
                    <Row label="Ditutup">
                        {shift.closed_at === null ? 'Masih berjalan' : formatStoreTime(shift.closed_at)}
                    </Row>
                    <Row label="Uang awal">{formatRupiah(shift.opening_cash)}</Row>
                    <Row label="Seharusnya di laci">{formatRupiah(expected_cash)}</Row>
                    <Row label="Uang dihitung">
                        {shift.counted_cash === null ? 'Belum dihitung' : formatRupiah(shift.counted_cash)}
                    </Row>
                </dl>
                <p className="mt-4 text-sm text-ink/60">Seharusnya di laci = uang awal + penjualan tunai.</p>
            </Panel>

            <Link href="/logout" method="post" as="button" className={`mt-8 ${buttonClass('primary', true)}`}>
                Keluar
            </Link>
        </AppLayout>
    );
}

function CashDifference({ amount }: { amount: number | null }) {
    if (amount === null) {
        return <p className="mt-3 text-ink/60">Selisihnya tampil setelah uang laci dihitung.</p>;
    }
    if (amount === 0) {
        return <p className="mt-3 font-serif text-4xl text-pine">Pas, tidak ada selisih</p>;
    }

    const label = amount < 0 ? 'Kurang' : 'Lebih';
    const color = amount < 0 ? 'text-brick' : 'text-ink';

    return (
        <p className={`mt-3 font-serif text-4xl tabular-nums ${color}`}>
            {label} {formatRupiah(Math.abs(amount))}
        </p>
    );
}

function Row({ label, children }: { label: string; children: ReactNode }) {
    return (
        <>
            <dt className="text-ink/60">{label}</dt>
            <dd className="text-right font-medium tabular-nums">{children}</dd>
        </>
    );
}
