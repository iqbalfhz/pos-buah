import { Form, Link } from '@inertiajs/react';

import Badge from '@/components/Badge';
import Field from '@/components/Field';
import LedgerRow from '@/components/LedgerRow';
import PageHeader from '@/components/PageHeader';
import Panel from '@/components/Panel';
import SubmitButton from '@/components/SubmitButton';
import AppLayout from '@/layouts/AppLayout';
import { CASH_OUT_LABELS } from '@/lib/cashOuts';
import { formatRupiah } from '@/lib/products';
import { formatStoreTime, SHIFT_LABELS } from '@/lib/shifts';
import type { Cancelling, CashOutEntry, Shift } from '@/types';

interface Props {
    cash_out: CashOutEntry;
    /** The shared `shift` is the user's open one, maybe another. */
    drawer_shift: Shift;
    /** Who ran the shift, maybe not who took the money. */
    cashier: string;
    cancelling: Cancelling | null;
    /** Karyawan cancel only what they took, while that shift is open. */
    can_cancel: boolean;
}

export default function CashOutsShow({
    cash_out: cashOut,
    drawer_shift: shift,
    cashier,
    cancelling,
    can_cancel,
}: Props) {
    return (
        <AppLayout title="Kas keluar">
            <PageHeader
                title="Kas keluar"
                description={
                    <span className="flex flex-wrap items-center gap-x-3 gap-y-1">
                        {CASH_OUT_LABELS[cashOut.kind]}, {formatStoreTime(cashOut.created_at)}
                        {cashOut.cancelled_at && <Badge tone="danger">Dibatalkan</Badge>}
                    </span>
                }
                back={{ href: '/cash-outs/create', label: 'Kas keluar' }}
            />

            <Panel title={formatRupiah(cashOut.amount)} className="max-w-md">
                <dl className="mt-4 text-sm">
                    <LedgerRow label="Untuk">{cashOut.note}</LedgerRow>
                    <LedgerRow label="Jenis">{CASH_OUT_LABELS[cashOut.kind]}</LedgerRow>
                    <LedgerRow label="Dari laci">
                        <Link href={`/shifts/${shift.id}`} className="font-medium text-pine hover:underline">
                            {SHIFT_LABELS[shift.kind]}, {cashier}
                        </Link>
                    </LedgerRow>
                    <LedgerRow label="Diambil">{cashOut.user_name}</LedgerRow>
                    {cancelling && cashOut.cancelled_at && (
                        <>
                            <LedgerRow label="Dibatalkan">
                                {cancelling.by}, {formatStoreTime(cashOut.cancelled_at)}
                            </LedgerRow>
                            <LedgerRow label="Alasan">{cancelling.reason}</LedgerRow>
                        </>
                    )}
                </dl>

                {can_cancel && <CancelForm cashOut={cashOut} />}
            </Panel>
        </AppLayout>
    );
}

function CancelForm({ cashOut }: { cashOut: CashOutEntry }) {
    const profit = cashOut.kind === 'biaya_toko' ? ' Laba naik lagi karena biaya ini tidak dihitung.' : '';

    return (
        <details className="mt-6 border-t border-ink/10 pt-4">
            <summary className="cursor-pointer text-sm font-medium text-brick hover:underline">
                Batalkan kas keluar
            </summary>
            <p className="mt-3 text-sm text-ink/70">
                {formatRupiah(cashOut.amount)} dihitung ada di laci lagi.{profit} Pembatalan tidak bisa diurungkan.
            </p>
            <Form action={`/cash-outs/${cashOut.id}/cancellations`} method="post" className="mt-4 flex flex-col gap-5">
                {({ errors, processing }) => (
                    <>
                        <Field label="Alasan" name="reason" maxLength={255} error={errors.reason} required />
                        <SubmitButton processing={processing} busyLabel="Membatalkan..." variant="danger">
                            Batalkan kas keluar
                        </SubmitButton>
                    </>
                )}
            </Form>
        </details>
    );
}
