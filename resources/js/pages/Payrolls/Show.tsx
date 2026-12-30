import { Form } from '@inertiajs/react';

import Badge from '@/components/Badge';
import Field from '@/components/Field';
import LedgerRow from '@/components/LedgerRow';
import PageHeader from '@/components/PageHeader';
import Panel from '@/components/Panel';
import PayrollLines from '@/components/PayrollLines';
import SubmitButton from '@/components/SubmitButton';
import AppLayout from '@/layouts/AppLayout';
import { formatRupiah } from '@/lib/products';
import { formatDays } from '@/lib/reports';
import { formatStoreTime } from '@/lib/shifts';
import type { Cancelling, Payroll } from '@/types';

interface Props {
    payroll: Payroll;
    cancelling: Cancelling | null;
    /** Only the karyawan's latest payment, on the day it was paid. */
    can_cancel: boolean;
}

export default function PayrollsShow({ payroll, cancelling, can_cancel }: Props) {
    const isCancelled = payroll.cancelled_at !== null;

    return (
        <AppLayout title="Gaji">
            <PageHeader
                title={`Gaji ${payroll.karyawan}`}
                description={
                    <span className="flex flex-wrap items-center gap-x-3 gap-y-1">
                        Dibayar {formatStoreTime(payroll.created_at)}
                        {isCancelled && <Badge tone="danger">Dibatalkan</Badge>}
                    </span>
                }
                back={{ href: '/payrolls', label: 'Gaji' }}
            />

            <Panel title={formatRupiah(payroll.total)} className="max-w-md">
                <p className="mt-3 text-sm">
                    <PayrollLines payroll={payroll} />
                </p>
                <dl className="mt-4 border-t border-ink/10 pt-3 text-sm">
                    <LedgerRow label="Shift tanggal">{formatDays(payroll.first_day, payroll.last_day)}</LedgerRow>
                    {cancelling && payroll.cancelled_at && (
                        <>
                            <LedgerRow label="Dibatalkan">
                                {cancelling.by}, {formatStoreTime(payroll.cancelled_at)}
                            </LedgerRow>
                            <LedgerRow label="Alasan batal">{cancelling.reason}</LedgerRow>
                        </>
                    )}
                </dl>

                {can_cancel && <CancelForm payroll={payroll} />}
                {!can_cancel && !isCancelled && (
                    <p className="mt-6 border-t border-ink/10 pt-4 text-sm text-ink/60">
                        Yang bisa dibatalkan hanya gaji terakhir karyawan ini, di hari gajinya dibayar.
                    </p>
                )}
            </Panel>
        </AppLayout>
    );
}

function CancelForm({ payroll }: { payroll: Payroll }) {
    return (
        <details className="mt-6 border-t border-ink/10 pt-4">
            <summary className="cursor-pointer text-sm font-medium text-brick hover:underline">Batalkan gaji</summary>
            <p className="mt-3 text-sm text-ink/70">
                Shift yang dibayar dengan gaji ini kembali menjadi belum dibayar, jadi bisa digaji ulang, dan gajinya
                tidak lagi dihitung di Laporan. Kalau gajinya diambil dari laci, batalkan juga kas keluar "Diambil
                pemilik"-nya.{' '}
                {payroll.advance_deduction > 0 && 'Kasbon yang dipotong di gaji ini kembali menjadi utang. '}
                Pembatalan tidak bisa diurungkan.
            </p>
            <Form action={`/payrolls/${payroll.id}/cancellations`} method="post" className="mt-4 flex flex-col gap-5">
                {({ errors, processing }) => (
                    <>
                        <Field label="Alasan" name="reason" maxLength={255} error={errors.reason} required />
                        <SubmitButton processing={processing} busyLabel="Membatalkan..." variant="danger">
                            Batalkan gaji
                        </SubmitButton>
                    </>
                )}
            </Form>
        </details>
    );
}
