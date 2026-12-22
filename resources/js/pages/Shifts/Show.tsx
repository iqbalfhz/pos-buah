import { Form, Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import PageHeader from '@/components/PageHeader';
import Panel from '@/components/Panel';
import SubmitButton from '@/components/SubmitButton';
import AppLayout from '@/layouts/AppLayout';
import { buttonClass } from '@/lib/buttons';
import { formatRupiah } from '@/lib/products';
import { formatDuration } from '@/lib/reports';
import { formatStoreTime, SHIFT_LABELS } from '@/lib/shifts';
import type { SharedProps, Shift, User } from '@/types';

interface Props {
    /** The shared `shift` is the user's open one, maybe another. */
    shown_shift: Shift;
    expected_cash: number;
    cash_difference: number | null;
    cashier: string;
    /** `null` while running or uncounted. */
    overtime_minutes: number | null;
    /** Pemilik decide whether an offline shift is paid, until a payment covers it. */
    can_review: boolean;
}

export default function ShiftsShow(props: Props) {
    const { shown_shift: shift, expected_cash, cash_difference, cashier, can_review } = props;
    const { user } = usePage<SharedProps & { user: User }>().props;

    return (
        <AppLayout title={SHIFT_LABELS[shift.kind]}>
            <PageHeader
                title={SHIFT_LABELS[shift.kind]}
                description={`${cashier}, dibuka ${formatStoreTime(shift.opened_at)}`}
                back={user.role === 'pemilik' ? { href: '/reports', label: 'Laporan' } : undefined}
            />

            {can_review && <ReviewNotice {...props} />}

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

function ReviewNotice({ shown_shift: shift, cashier, overtime_minutes }: Props) {
    const isRefused = shift.pay_refused && !shift.needs_review;

    return (
        <section className="mb-8 max-w-xl rounded-xl bg-brick/[0.06] p-5 text-sm ring-1 ring-brick/20">
            <h2 className="font-medium text-brick">
                {isRefused ? 'Shift ini tidak dibayar' : 'Shift offline ini dicek dulu sebelum dibayar'}
            </h2>
            <p className="mt-1 text-ink/70">
                {isRefused
                    ? 'Kalau ternyata keliru, shift ini masih bisa dibayar selama gajinya belum dibayar.'
                    : `Jam buka dan tutupnya dari PC kasir, karena internet sedang putus. Pastikan ${cashier} memang bekerja di jam itu.`}
            </p>
            <dl className="mt-3 grid max-w-xs grid-cols-[1fr_auto] gap-y-1 tabular-nums">
                <dt className="text-ink/60">Dibuka</dt>
                <dd className="text-right">{formatStoreTime(shift.opened_at)}</dd>
                <dt className="text-ink/60">Ditutup</dt>
                <dd className="text-right">
                    {shift.closed_at === null ? 'Masih berjalan' : formatStoreTime(shift.closed_at)}
                </dd>
                <dt className="text-ink/60">Lembur</dt>
                <dd className="text-right">{overtime_minutes ? formatDuration(overtime_minutes) : '—'}</dd>
            </dl>
            <div className="mt-4 flex flex-wrap gap-3">
                <ReviewButton shift={shift} isPaid>
                    {isRefused ? 'Bayar juga' : 'Sudah dicek'}
                </ReviewButton>
                {!isRefused && (
                    <ReviewButton shift={shift} isPaid={false}>
                        Jangan dibayar
                    </ReviewButton>
                )}
            </div>
        </section>
    );
}

function ReviewButton({ shift, isPaid, children }: { shift: Shift; isPaid: boolean; children: ReactNode }) {
    return (
        <Form action={`/shifts/${shift.id}/reviews`} method="post">
            {({ processing }) => (
                <>
                    <input type="hidden" name="is_paid" value={isPaid ? '1' : '0'} />
                    <SubmitButton processing={processing} variant={isPaid ? 'primary' : 'danger'}>
                        {children}
                    </SubmitButton>
                </>
            )}
        </Form>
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
