import { Form } from '@inertiajs/react';

import Badge from '@/components/Badge';
import Field from '@/components/Field';
import LedgerRow from '@/components/LedgerRow';
import PageHeader from '@/components/PageHeader';
import Panel from '@/components/Panel';
import SubmitButton from '@/components/SubmitButton';
import AppLayout from '@/layouts/AppLayout';
import { formatQuantity, formatRupiah, PRICE_UNITS } from '@/lib/products';
import { formatStoreTime } from '@/lib/shifts';
import type { Cancelling, StockEntry } from '@/types';

interface Props {
    entry: StockEntry;
    cancelling: Cancelling | null;
    /** Karyawan cancel only what they recorded during the shift they have open. */
    can_cancel: boolean;
}

export default function StockEntriesShow({ entry, cancelling, can_cancel }: Props) {
    return (
        <AppLayout title="Stok masuk">
            <PageHeader
                title="Stok masuk"
                description={
                    <span className="flex flex-wrap items-center gap-x-3 gap-y-1">
                        {formatStoreTime(entry.created_at)}
                        {entry.cancelled_at && <Badge tone="danger">Dibatalkan</Badge>}
                    </span>
                }
                back={{ href: '/stock-entries/create', label: 'Stok masuk' }}
            />

            <Panel
                title={`${entry.product_name}, ${formatQuantity(entry.sell_by, entry.quantity)}`}
                className="max-w-md"
            >
                <dl className="mt-4 text-sm">
                    <LedgerRow label="Harga beli">{formatRupiah(entry.cost)}</LedgerRow>
                    {/* Stock recorded before suppliers had a list may have none. */}
                    <LedgerRow label="Pemasok">{entry.supplier_name ?? '—'}</LedgerRow>
                    <LedgerRow label="Pembayaran">{entry.on_credit ? 'Belum dibayar (tempo)' : 'Lunas'}</LedgerRow>
                    <LedgerRow label="Dicatat">{entry.user_name}</LedgerRow>
                    {cancelling && entry.cancelled_at && (
                        <>
                            <LedgerRow label="Dibatalkan">
                                {cancelling.by}, {formatStoreTime(entry.cancelled_at)}
                            </LedgerRow>
                            <LedgerRow label="Alasan">{cancelling.reason}</LedgerRow>
                        </>
                    )}
                </dl>

                {can_cancel && <CancelForm entry={entry} />}
            </Panel>
        </AppLayout>
    );
}

function CancelForm({ entry }: { entry: StockEntry }) {
    const debt = entry.on_credit ? ` Utang ke ${entry.supplier_name} berkurang ${formatRupiah(entry.cost)}.` : '';

    return (
        <details className="mt-6 border-t border-ink/10 pt-4">
            <summary className="cursor-pointer text-sm font-medium text-brick hover:underline">
                Batalkan stok masuk
            </summary>
            <p className="mt-3 text-sm text-ink/70">
                Stok {entry.product_name} berkurang {formatQuantity(entry.sell_by, entry.quantity)}.{debt} Modal per{' '}
                {PRICE_UNITS[entry.sell_by]} kembali seperti sebelum stok ini masuk, kalau belum ada penjualan atau
                perubahan stok lain sesudahnya. Pembatalan tidak bisa diurungkan.
            </p>
            <Form
                action={`/stock-entries/${entry.id}/cancellations`}
                method="post"
                className="mt-4 flex flex-col gap-5"
            >
                {({ errors, processing }) => (
                    <>
                        <Field label="Alasan" name="reason" maxLength={255} error={errors.reason} required />
                        <SubmitButton processing={processing} busyLabel="Membatalkan..." variant="danger">
                            Batalkan stok masuk
                        </SubmitButton>
                    </>
                )}
            </Form>
        </details>
    );
}
