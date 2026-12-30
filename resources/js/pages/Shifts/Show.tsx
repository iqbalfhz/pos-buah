import { Form, Link, usePage } from '@inertiajs/react';
import { Fragment, type ReactNode } from 'react';

import PageHeader from '@/components/PageHeader';
import Panel from '@/components/Panel';
import SubmitButton from '@/components/SubmitButton';
import TextLink from '@/components/TextLink';
import AppLayout from '@/layouts/AppLayout';
import { buttonClass } from '@/lib/buttons';
import { formatRupiah } from '@/lib/products';
import { formatDuration } from '@/lib/reports';
import { cashCountLines, formatStoreTime, SHIFT_LABELS } from '@/lib/shifts';
import type { SharedProps, Shift, ShiftDrawer, User } from '@/types';

interface Props {
    /** The shared `shift` is the user's open one, maybe another. */
    shown_shift: Shift;
    drawer: ShiftDrawer;
    /** Once the shift is closed, by its cashier or pemilik. */
    can_print: boolean;
    cashier: string;
    /** `null` while running or uncounted. */
    overtime_minutes: number | null;
    /** Pemilik decide whether an offline shift is paid, until a payment covers it. */
    can_review: boolean;
    /** Pemilik decide whether a karyawan's overtime is paid, until a payment covers it. */
    can_review_overtime: boolean;
}

export default function ShiftsShow(props: Props) {
    const { shown_shift: shift, drawer, can_print, cashier, can_review, can_review_overtime } = props;
    const { user } = usePage<SharedProps & { user: User }>().props;

    return (
        <AppLayout title={SHIFT_LABELS[shift.kind]}>
            <PageHeader
                title={SHIFT_LABELS[shift.kind]}
                description={`${cashier}, dibuka ${formatStoreTime(shift.opened_at)}`}
                back={user.role === 'pemilik' ? { href: '/reports', label: 'Laporan' } : undefined}
            />

            {(can_review || can_review_overtime) && (
                <div className="mb-8 flex max-w-xl flex-col gap-4">
                    {can_review && <ReviewNotice {...props} />}
                    {can_review_overtime && <OvertimeNotice {...props} />}
                </div>
            )}

            <Panel
                title="Uang laci"
                className="max-w-md"
                action={
                    can_print && (
                        <TextLink href={`/shifts/${shift.id}/receipt`} icon>
                            Cetak struk shift
                        </TextLink>
                    )
                }
            >
                <CashDifference amount={drawer.cash_difference} />

                <dl className="mt-6 grid grid-cols-[auto_1fr] gap-x-8 gap-y-3 border-t border-ink/10 pt-5 text-sm">
                    <Row label="Ditutup">
                        {shift.closed_at === null ? 'Masih berjalan' : formatStoreTime(shift.closed_at)}
                    </Row>
                    <Row label="Uang awal">{formatRupiah(shift.opening_cash)}</Row>
                    {drawer.refunded_by_suppliers > 0 && (
                        <Row label="Retur pemasok">{formatRupiah(drawer.refunded_by_suppliers)}</Row>
                    )}
                    {drawer.cash_taken_out > 0 && <Row label="Kas keluar">{formatRupiah(-drawer.cash_taken_out)}</Row>}
                    {drawer.paid_to_suppliers > 0 && (
                        <Row label="Bayar pemasok">{formatRupiah(-drawer.paid_to_suppliers)}</Row>
                    )}
                    {drawer.refunded_deposits > 0 && (
                        <Row label="DP dikembalikan">{formatRupiah(-drawer.refunded_deposits)}</Row>
                    )}
                    {drawer.refunded_returns > 0 && (
                        <Row label="Uang retur">{formatRupiah(-drawer.refunded_returns)}</Row>
                    )}
                    {drawer.advances > 0 && <Row label="Kasbon">{formatRupiah(-drawer.advances)}</Row>}
                    <Row label="Seharusnya di laci">{formatRupiah(drawer.expected_cash)}</Row>
                    <Row label="Uang dihitung">
                        {shift.counted_cash === null ? 'Belum dihitung' : formatRupiah(shift.counted_cash)}
                    </Row>
                    {shift.cash_count !== null &&
                        cashCountLines(shift.cash_count).map((line) => (
                            <Fragment key={line.label}>
                                <dt className="pl-4 text-ink/50">{line.label}</dt>
                                <dd className="text-right text-ink/60 tabular-nums">{formatRupiah(line.amount)}</dd>
                            </Fragment>
                        ))}
                </dl>
                <p className="mt-4 text-sm text-ink/60">
                    Seharusnya di laci = uang awal + penjualan tunai + pelunasan bon tunai + DP pesanan tunai + uang
                    retur pemasok ke laci − kas keluar − bayar pemasok, DP dikembalikan, dan uang retur pembeli dari
                    laci. Pesanan yang diambil hanya menambah sisa yang dibayar saat itu.
                </p>
            </Panel>

            <Link href="/logout" method="post" as="button" className={`mt-8 ${buttonClass('primary', true)}`}>
                Keluar
            </Link>
        </AppLayout>
    );
}

function ReviewNotice({ shown_shift: shift, cashier, overtime_minutes }: Props) {
    const isRefused = shift.pay_refused && !shift.needs_review;
    const action = `/shifts/${shift.id}/reviews`;

    return (
        <DecisionNotice
            title={isRefused ? 'Shift ini tidak dibayar' : 'Shift offline ini dicek dulu sebelum dibayar'}
            description={
                isRefused
                    ? 'Kalau ternyata keliru, shift ini masih bisa dibayar selama gajinya belum dibayar.'
                    : `Jam buka dan tutupnya dari PC kasir, karena internet sedang putus. Pastikan ${cashier} memang bekerja di jam itu.`
            }
        >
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
                <DecisionButton action={action} name="is_paid" yes>
                    {isRefused ? 'Bayar juga' : 'Sudah dicek'}
                </DecisionButton>
                {!isRefused && (
                    <DecisionButton action={action} name="is_paid" yes={false}>
                        Jangan dibayar
                    </DecisionButton>
                )}
            </div>
        </DecisionNotice>
    );
}

function OvertimeNotice({ shown_shift: shift, cashier, overtime_minutes }: Props) {
    const isRejected = shift.overtime_approved === false;
    const duration = formatDuration(overtime_minutes ?? 0);
    const action = `/shifts/${shift.id}/overtime-approvals`;

    return (
        <DecisionNotice
            title={isRejected ? `Lembur ${duration} ditolak` : `Lembur ${duration} menunggu persetujuan`}
            description={
                isRejected
                    ? 'Upah shift-nya tetap dibayar, lemburnya tidak. Kalau ternyata keliru, lembur ini masih bisa disetujui selama gajinya belum dibayar.'
                    : `${cashier} bekerja lewat jam 22.00 sampai shift ditutup. Lembur ini baru ikut dibayar setelah disetujui.`
            }
        >
            <div className="mt-4 flex flex-wrap gap-3">
                <DecisionButton action={action} name="is_approved" yes>
                    {isRejected ? 'Setujui juga' : 'Setujui lembur'}
                </DecisionButton>
                {!isRejected && (
                    <DecisionButton action={action} name="is_approved" yes={false}>
                        Tolak lembur
                    </DecisionButton>
                )}
            </div>
        </DecisionNotice>
    );
}

function DecisionNotice({ title, description, children }: { title: string; description: string; children: ReactNode }) {
    return (
        <section className="rounded-xl bg-brick/6 p-5 text-sm ring-1 ring-brick/20">
            <h2 className="font-medium text-brick">{title}</h2>
            <p className="mt-1 text-ink/70">{description}</p>
            {children}
        </section>
    );
}

interface DecisionButtonProps {
    action: string;
    /** The field the server reads the answer from. */
    name: string;
    yes: boolean;
    children: ReactNode;
}

function DecisionButton({ action, name, yes, children }: DecisionButtonProps) {
    return (
        <Form action={action} method="post">
            {({ processing }) => (
                <>
                    <input type="hidden" name={name} value={yes ? '1' : '0'} />
                    <SubmitButton processing={processing} variant={yes ? 'primary' : 'danger'}>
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
