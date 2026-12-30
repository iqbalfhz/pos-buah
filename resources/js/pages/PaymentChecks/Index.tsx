import { Form, Link } from '@inertiajs/react';
import { Check } from 'lucide-react';

import Badge from '@/components/Badge';
import DateFilter from '@/components/DateFilter';
import EmptyState from '@/components/EmptyState';
import PageHeader from '@/components/PageHeader';
import SubmitButton from '@/components/SubmitButton';
import AppLayout from '@/layouts/AppLayout';
import { checkTotals } from '@/lib/paymentChecks';
import { formatRupiah } from '@/lib/products';
import { PAYMENT_LABELS } from '@/lib/sales';
import { formatStoreClock, formatStoreTime } from '@/lib/shifts';
import type { BankPayment } from '@/types';

interface Props {
    date: string;
    /** The oldest first. */
    payments: BankPayment[];
}

export default function PaymentChecksIndex({ date, payments }: Props) {
    return (
        <AppLayout title="Cek pembayaran">
            <PageHeader
                title="Cek pembayaran"
                description="QRIS dan transfer yang masuk di tanggal ini. Centang setelah uangnya terlihat di rekening toko."
                actions={
                    <DateFilter action="/payment-checks" label="Tanggal" name="date" value={date} button="Tampilkan" />
                }
            />

            {payments.length === 0 ? (
                <EmptyState>Tidak ada QRIS atau transfer di tanggal ini.</EmptyState>
            ) : (
                <>
                    <Totals payments={payments} />
                    <ol className="mt-6 divide-y divide-ink/10 rounded-xl bg-white/70 ring-1 ring-ink/10">
                        {payments.map((payment) => (
                            <PaymentRow key={`${payment.kind}-${payment.id}`} payment={payment} />
                        ))}
                    </ol>
                </>
            )}
        </AppLayout>
    );
}

function Totals({ payments }: { payments: BankPayment[] }) {
    const totals = checkTotals(payments);

    return (
        <dl className="flex flex-wrap gap-x-10 gap-y-4 border-y border-ink/10 py-5">
            <Total label="QRIS" value={formatRupiah(totals.qris)} />
            <Total label="Transfer" value={formatRupiah(totals.transfer)} />
            <Total label="Sudah dicek" value={`${totals.checked} dari ${totals.toCheck}`} />
        </dl>
    );
}

function Total({ label, value }: { label: string; value: string }) {
    return (
        <div>
            <dt className="text-sm text-ink/60">{label}</dt>
            <dd className="mt-1 text-2xl font-semibold tracking-tight tabular-nums">{value}</dd>
        </div>
    );
}

function PaymentRow({ payment }: { payment: BankPayment }) {
    const { check } = payment;

    return (
        <li className="flex flex-wrap items-center gap-x-6 gap-y-3 px-4 py-3.5 sm:px-5">
            <div className="min-w-0 flex-1">
                <p className="flex flex-wrap items-center gap-2 text-sm text-ink/60">
                    <time dateTime={payment.paid_at} className="font-medium text-ink tabular-nums">
                        {formatStoreClock(payment.paid_at)}
                    </time>
                    <Badge>{PAYMENT_LABELS[payment.method]}</Badge>
                    {payment.is_before_checks && check === null && <span>Sebelum cek dimulai</span>}
                </p>
                <div className="mt-0.5 flex flex-wrap items-baseline justify-between gap-x-6">
                    <Link href={payment.href} className="min-w-0 font-medium break-words text-pine hover:underline">
                        {payment.description}
                    </Link>
                    <p className="ml-auto font-medium tabular-nums">{formatRupiah(payment.amount)}</p>
                </div>
                {check !== null && (
                    <p className="mt-0.5 flex items-center gap-1.5 text-sm text-pine">
                        <Check size={16} aria-hidden />
                        Masuk, dicek {check.checked_by} {formatStoreTime(check.checked_at)}
                    </p>
                )}
            </div>
            {check === null ? <CheckForm payment={payment} /> : <UncheckForm checkId={check.id} />}
        </li>
    );
}

function CheckForm({ payment }: { payment: BankPayment }) {
    return (
        <Form action="/payment-checks" method="post" options={{ preserveScroll: true }} className="w-full sm:w-auto">
            {({ errors, processing }) => (
                <>
                    <input type="hidden" name="kind" value={payment.kind} />
                    <input type="hidden" name="id" value={payment.id} />
                    <SubmitButton processing={processing} busyLabel="Mencentang...">
                        Sudah masuk
                    </SubmitButton>
                    {errors.id && <p className="mt-2 text-sm text-brick">{errors.id}</p>}
                </>
            )}
        </Form>
    );
}

function UncheckForm({ checkId }: { checkId: number }) {
    return (
        <Form
            action={`/payment-checks/${checkId}`}
            method="delete"
            options={{ preserveScroll: true }}
            className="w-full sm:w-auto"
        >
            {({ errors, processing }) => (
                <>
                    <SubmitButton processing={processing} busyLabel="Membatalkan..." variant="secondary">
                        Batalkan centang
                    </SubmitButton>
                    {errors.payment_check && <p className="mt-2 text-sm text-brick">{errors.payment_check}</p>}
                </>
            )}
        </Form>
    );
}
