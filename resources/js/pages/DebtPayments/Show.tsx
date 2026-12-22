import { Form } from '@inertiajs/react';
import { Printer } from 'lucide-react';

import Badge from '@/components/Badge';
import Field from '@/components/Field';
import PageHeader from '@/components/PageHeader';
import { CancelMark, ReceiptDesk, ReceiptPaper, ReceiptRow, ReceiptTotal } from '@/components/Receipt';
import SubmitButton from '@/components/SubmitButton';
import AppLayout from '@/layouts/AppLayout';
import { buttonClass } from '@/lib/buttons';
import { usePrintWhenSaved } from '@/lib/print';
import { formatRupiah } from '@/lib/products';
import { PAYMENT_LABELS } from '@/lib/sales';
import { formatStoreTime } from '@/lib/shifts';
import type { Cancelling, DebtPayment, Settings } from '@/types';

interface Props {
    payment: DebtPayment;
    customer_id: number;
    customer: string;
    cashier: string;
    cancelling: Cancelling | null;
    /** Karyawan cancel only payments of their open shift. */
    can_cancel: boolean;
    settings: Settings;
}

export default function DebtPaymentsShow(props: Props) {
    const { payment, customer_id, customer, cashier, cancelling, can_cancel, settings } = props;
    usePrintWhenSaved();

    return (
        <AppLayout title={`Pembayaran ${customer}`}>
            <PageHeader
                title="Pembayaran bon"
                description={
                    <span className="flex flex-wrap items-center gap-x-3 gap-y-1">
                        {customer}, {formatStoreTime(payment.created_at)}, {PAYMENT_LABELS[payment.payment_method]},
                        kasir {cashier}
                        {payment.cancelled_at && <Badge tone="danger">Dibatalkan</Badge>}
                    </span>
                }
                back={{ href: `/customers/${customer_id}`, label: customer }}
            />

            <div className="flex flex-wrap items-start gap-x-12 gap-y-8">
                <ReceiptDesk>
                    <ReceiptPaper
                        settings={settings}
                        heading={
                            <>
                                <p className="font-semibold">PEMBAYARAN BON</p>
                                <p>{formatStoreTime(payment.created_at)}</p>
                                <p>Kasir: {cashier}</p>
                            </>
                        }
                    >
                        {cancelling && payment.cancelled_at && (
                            <CancelMark at={payment.cancelled_at} by={cancelling.by} reason={cancelling.reason} />
                        )}
                        <div className="mt-2 border-t border-dashed border-black/60 pt-1.5">
                            <p className="break-words">Pelanggan: {customer}</p>
                            <ReceiptTotal label="Dibayar">{formatRupiah(payment.amount)}</ReceiptTotal>
                            <ReceiptRow label="Cara bayar">{PAYMENT_LABELS[payment.payment_method]}</ReceiptRow>
                            <ReceiptRow label="Sisa utang">{formatRupiah(payment.customer_debt)}</ReceiptRow>
                        </div>
                    </ReceiptPaper>
                </ReceiptDesk>

                <div className="flex w-full max-w-56 flex-col gap-3 print:hidden">
                    <button type="button" onClick={() => window.print()} className={buttonClass('secondary')}>
                        <Printer size={16} aria-hidden />
                        Cetak ulang
                    </button>
                    {can_cancel && <CancelForm payment={payment} customer={customer} />}
                </div>
            </div>
        </AppLayout>
    );
}

function CancelForm({ payment, customer }: { payment: DebtPayment; customer: string }) {
    const leavesTheDrawer = payment.payment_method === 'cash' ? ' Uang tunainya keluar lagi dari hitungan laci.' : '';

    return (
        <details className="mt-3">
            <summary className="cursor-pointer text-center text-sm font-medium text-brick hover:underline">
                Batalkan pembayaran
            </summary>
            <p className="mt-3 text-sm text-ink/70">
                Utang {customer} naik lagi {formatRupiah(payment.amount)}.{leavesTheDrawer} Pembatalan tidak bisa
                diurungkan.
            </p>
            <Form
                action={`/debt-payments/${payment.id}/cancellations`}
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
