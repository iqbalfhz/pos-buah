import { Form } from '@inertiajs/react';

import Badge from '@/components/Badge';
import Field from '@/components/Field';
import LedgerRow from '@/components/LedgerRow';
import PageHeader from '@/components/PageHeader';
import Panel from '@/components/Panel';
import SubmitButton from '@/components/SubmitButton';
import AppLayout from '@/layouts/AppLayout';
import { formatQuantity, formatRupiah } from '@/lib/products';
import { formatStoreTime } from '@/lib/shifts';
import type { Cancelling, StockLoss } from '@/types';

interface Props {
    loss: StockLoss;
    cancelling: Cancelling | null;
    /** Only today's. Karyawan cancel only what they recorded during the shift they have open. */
    can_cancel: boolean;
}

export default function StockLossesShow({ loss, cancelling, can_cancel }: Props) {
    const quantity = formatQuantity(loss.sell_by, -loss.quantity);

    return (
        <AppLayout title="Buah terbuang">
            <PageHeader
                title="Buah terbuang"
                description={
                    <span className="flex flex-wrap items-center gap-x-3 gap-y-1">
                        {formatStoreTime(loss.created_at)}
                        {loss.cancelled_at && <Badge tone="danger">Dibatalkan</Badge>}
                    </span>
                }
                back={{ href: '/stock-losses/create', label: 'Buah terbuang' }}
            />

            <Panel title={`${loss.product_name}, ${quantity}`} className="max-w-md">
                <dl className="mt-4 text-sm">
                    <LedgerRow label="Nilai">{formatRupiah(-loss.cost)}</LedgerRow>
                    <LedgerRow label="Alasan">{loss.reason}</LedgerRow>
                    <LedgerRow label="Dicatat">{loss.user_name}</LedgerRow>
                    {cancelling && loss.cancelled_at && (
                        <>
                            <LedgerRow label="Dibatalkan">
                                {cancelling.by}, {formatStoreTime(loss.cancelled_at)}
                            </LedgerRow>
                            <LedgerRow label="Alasan batal">{cancelling.reason}</LedgerRow>
                        </>
                    )}
                </dl>

                {can_cancel && <CancelForm loss={loss} quantity={quantity} />}
            </Panel>
        </AppLayout>
    );
}

function CancelForm({ loss, quantity }: { loss: StockLoss; quantity: string }) {
    return (
        <details className="mt-6 border-t border-ink/10 pt-4">
            <summary className="cursor-pointer text-sm font-medium text-brick hover:underline">
                Batalkan buah terbuang
            </summary>
            <p className="mt-3 text-sm text-ink/70">
                Stok {loss.product_name} bertambah lagi {quantity}, dan {formatRupiah(-loss.cost)} tidak lagi mengurangi
                laba hari ini. Modal rata-rata tidak berubah. Pembatalan tidak bisa diurungkan.
            </p>
            <Form action={`/stock-losses/${loss.id}/cancellations`} method="post" className="mt-4 flex flex-col gap-5">
                {({ errors, processing }) => (
                    <>
                        <Field label="Alasan" name="reason" maxLength={255} error={errors.reason} required />
                        <SubmitButton processing={processing} busyLabel="Membatalkan..." variant="danger">
                            Batalkan buah terbuang
                        </SubmitButton>
                    </>
                )}
            </Form>
        </details>
    );
}
