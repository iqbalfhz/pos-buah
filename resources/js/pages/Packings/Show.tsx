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
import type { Cancelling, Packing } from '@/types';

interface Props {
    packing: Packing;
    cancelling: Cancelling | null;
    /** Only today's. */
    can_cancel: boolean;
}

export default function PackingsShow({ packing, cancelling, can_cancel }: Props) {
    const pakets = formatQuantity('paket', packing.quantity);

    return (
        <AppLayout title="Packing">
            <PageHeader
                title="Packing"
                description={
                    <span className="flex flex-wrap items-center gap-x-3 gap-y-1">
                        {formatStoreTime(packing.created_at)}
                        {packing.cancelled_at && <Badge tone="danger">Dibatalkan</Badge>}
                    </span>
                }
                back={{ href: '/packings/create', label: 'Packing' }}
            />

            <Panel title={`${packing.product_name}, ${pakets}`} className="max-w-md">
                <dl className="mt-4 text-sm">
                    <LedgerRow label="Nilai">{formatRupiah(packing.cost)}</LedgerRow>
                    <LedgerRow label="Dicatat">{packing.user_name}</LedgerRow>
                    {cancelling && packing.cancelled_at && (
                        <>
                            <LedgerRow label="Dibatalkan">
                                {cancelling.by}, {formatStoreTime(packing.cancelled_at)}
                            </LedgerRow>
                            <LedgerRow label="Alasan batal">{cancelling.reason}</LedgerRow>
                        </>
                    )}
                </dl>

                <h3 className="mt-5 border-t border-ink/10 pt-4 font-serif text-lg">Isi paket</h3>
                {packing.fruits.length === 0 ? (
                    <p className="mt-2 text-sm text-ink/60">
                        Tidak tercatat, karena packing ini dicatat sebelum packing bisa dibatalkan.
                    </p>
                ) : (
                    <dl className="mt-2 text-sm">
                        {packing.fruits.map((fruit, index) => (
                            <LedgerRow
                                key={index}
                                label={`${fruit.product_name}, ${formatQuantity(fruit.sell_by, -fruit.quantity)}`}
                            >
                                {formatRupiah(-fruit.cost)}
                            </LedgerRow>
                        ))}
                    </dl>
                )}

                {can_cancel && <CancelForm packing={packing} pakets={pakets} />}
            </Panel>
        </AppLayout>
    );
}

function CancelForm({ packing, pakets }: { packing: Packing; pakets: string }) {
    return (
        <details className="mt-6 border-t border-ink/10 pt-4">
            <summary className="cursor-pointer text-sm font-medium text-brick hover:underline">
                Batalkan packing
            </summary>
            <p className="mt-3 text-sm text-ink/70">
                Buah di atas kembali ke stok, dan {pakets} {packing.product_name} ditarik dari stok, termasuk yang sudah
                terjual. Modal paket kembali seperti sebelum packing ini, kalau paketnya belum berubah sesudahnya.
                Pembatalan tidak bisa diurungkan.
            </p>
            <Form action={`/packings/${packing.id}/cancellations`} method="post" className="mt-4 flex flex-col gap-5">
                {({ errors, processing }) => (
                    <>
                        <Field label="Alasan" name="reason" maxLength={255} error={errors.reason} required />
                        <SubmitButton processing={processing} busyLabel="Membatalkan..." variant="danger">
                            Batalkan packing
                        </SubmitButton>
                    </>
                )}
            </Form>
        </details>
    );
}
