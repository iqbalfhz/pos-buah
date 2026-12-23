import { Form, Link } from '@inertiajs/react';

import Badge from '@/components/Badge';
import Field from '@/components/Field';
import LedgerRow from '@/components/LedgerRow';
import PageHeader from '@/components/PageHeader';
import Panel from '@/components/Panel';
import SubmitButton from '@/components/SubmitButton';
import AppLayout from '@/layouts/AppLayout';
import { formatRupiah } from '@/lib/products';
import { formatStoreTime, SHIFT_LABELS } from '@/lib/shifts';
import type { Cancelling, Shift, SupplierPayment } from '@/types';

/** The shift whose drawer paid, and who ran it. */
interface PaidFromDrawer {
    shift: Shift;
    cashier: string;
}

interface Props {
    payment: SupplierPayment;
    supplier_id: number;
    supplier: string;
    /** Who recorded the payment. */
    paid_by: string;
    /** `null` when paid outside the drawer. */
    drawer: PaidFromDrawer | null;
    cancelling: Cancelling | null;
}

export default function SupplierPaymentsShow({ payment, supplier_id, supplier, paid_by, drawer, cancelling }: Props) {
    return (
        <AppLayout title="Bayar pemasok">
            <PageHeader
                title="Bayar pemasok"
                description={
                    <span className="flex flex-wrap items-center gap-x-3 gap-y-1">
                        {supplier}, {formatStoreTime(payment.created_at)}
                        {payment.cancelled_at && <Badge tone="danger">Dibatalkan</Badge>}
                    </span>
                }
                back={{ href: `/suppliers/${supplier_id}`, label: supplier }}
            />

            <Panel title={formatRupiah(payment.amount)} className="max-w-md">
                <dl className="mt-4 text-sm">
                    <LedgerRow label="Pemasok">
                        <Link href={`/suppliers/${supplier_id}`} className="font-medium text-pine hover:underline">
                            {supplier}
                        </Link>
                    </LedgerRow>
                    <LedgerRow label="Uang dari">
                        {drawer ? (
                            <Link href={`/shifts/${drawer.shift.id}`} className="font-medium text-pine hover:underline">
                                Laci {SHIFT_LABELS[drawer.shift.kind]}, {drawer.cashier}
                            </Link>
                        ) : (
                            'Di luar laci'
                        )}
                    </LedgerRow>
                    <LedgerRow label="Dicatat">{paid_by}</LedgerRow>
                    {cancelling && payment.cancelled_at && (
                        <>
                            <LedgerRow label="Dibatalkan">
                                {cancelling.by}, {formatStoreTime(payment.cancelled_at)}
                            </LedgerRow>
                            <LedgerRow label="Alasan">{cancelling.reason}</LedgerRow>
                        </>
                    )}
                </dl>

                {!payment.cancelled_at && (
                    <CancelForm payment={payment} supplier={supplier} isFromDrawer={drawer !== null} />
                )}
            </Panel>
        </AppLayout>
    );
}

interface CancelFormProps {
    payment: SupplierPayment;
    supplier: string;
    isFromDrawer: boolean;
}

function CancelForm({ payment, supplier, isFromDrawer }: CancelFormProps) {
    const drawer = isFromDrawer ? ' Uangnya dihitung ada di laci lagi.' : '';

    return (
        <details className="mt-6 border-t border-ink/10 pt-4">
            <summary className="cursor-pointer text-sm font-medium text-brick hover:underline">
                Batalkan pembayaran
            </summary>
            <p className="mt-3 text-sm text-ink/70">
                {formatRupiah(payment.amount)} kembali jadi utang ke {supplier}.{drawer} Pembatalan tidak bisa
                diurungkan.
            </p>
            <Form
                action={`/supplier-payments/${payment.id}/cancellations`}
                method="post"
                className="mt-4 flex flex-col gap-5"
            >
                {({ errors, processing }) => (
                    <>
                        <Field label="Alasan" name="reason" maxLength={255} error={errors.reason} required />
                        <SubmitButton processing={processing} busyLabel="Membatalkan..." variant="danger">
                            Batalkan pembayaran
                        </SubmitButton>
                    </>
                )}
            </Form>
        </details>
    );
}
