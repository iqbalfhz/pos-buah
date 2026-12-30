import { Form, usePage } from '@inertiajs/react';
import { useState } from 'react';

import Badge from '@/components/Badge';
import DrawerSource from '@/components/DrawerSource';
import Field from '@/components/Field';
import LedgerRow from '@/components/LedgerRow';
import PageHeader from '@/components/PageHeader';
import Panel from '@/components/Panel';
import Section from '@/components/Section';
import SubmitButton from '@/components/SubmitButton';
import AppLayout from '@/layouts/AppLayout';
import { formatQuantity, formatRupiah, PRICE_UNITS, QUANTITY_UNITS } from '@/lib/products';
import { formatStoreTime } from '@/lib/shifts';
import { describeRefund, priceOfReturning } from '@/lib/supplierReturns';
import type { Cancelling, Drawer, Returned, SharedProps, StockEntry, SupplierReturn } from '@/types';

interface Props {
    entry: StockEntry;
    cancelling: Cancelling | null;
    /** Karyawan cancel only what they recorded during the shift they have open. */
    can_cancel: boolean;
    /** Newest first, cancelled or not. */
    returns: SupplierReturn[];
    /** What went back to the supplier in returns that weren't cancelled. */
    returned: Returned;
    /** Pemilik return what is left of a stock entry that wasn't cancelled. */
    can_return: boolean;
    /** Only while pemilik may return paid stock, and `null` while no shift is running. */
    drawer: Drawer | null;
}

export default function StockEntriesShow(props: Props) {
    const { entry, cancelling, can_cancel, returns, returned, can_return, drawer } = props;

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
                    {entry.transport_cost > 0 && (
                        <LedgerRow label="Ongkos angkut">{formatRupiah(entry.transport_cost)}</LedgerRow>
                    )}
                    {/* Stock recorded before suppliers had a list may have none. */}
                    <LedgerRow label="Pemasok">{entry.supplier_name ?? '—'}</LedgerRow>
                    <LedgerRow label="Pembayaran">{entry.on_credit ? 'Belum dibayar (tempo)' : 'Lunas'}</LedgerRow>
                    {returned.quantity > 0 && (
                        <LedgerRow label="Diretur">
                            {formatQuantity(entry.sell_by, returned.quantity)}, {formatRupiah(returned.cost)}
                        </LedgerRow>
                    )}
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

                {can_return && <ReturnForm entry={entry} returned={returned} drawer={drawer} />}
                {can_cancel && <CancelForm entry={entry} />}
            </Panel>

            {returns.length > 0 && (
                <Section title="Retur ke pemasok">
                    <ul className="max-w-md divide-y divide-ink/10 border-y border-ink/10">
                        {returns.map((supplierReturn) => (
                            <ReturnItem key={supplierReturn.id} entry={entry} supplierReturn={supplierReturn} />
                        ))}
                    </ul>
                </Section>
            )}
        </AppLayout>
    );
}

interface ReturnFormProps {
    entry: StockEntry;
    returned: Returned;
    drawer: Drawer | null;
}

/** The fruit goes back at what it was bought for, which the form works out as pemilik type. */
function ReturnForm({ entry, returned, drawer }: ReturnFormProps) {
    const [quantity, setQuantity] = useState('');
    const left = entry.quantity - returned.quantity;
    const supplier = entry.supplier_name ?? 'pemasok';
    const count = Number(quantity);
    const price =
        Number.isInteger(count) && count >= 1 && count <= left ? priceOfReturning(entry, count, returned) : null;
    const outcome = entry.on_credit ? `Utang ke ${supplier} berkurang` : 'Uang yang kembali';

    return (
        <details className="mt-6 border-t border-ink/10 pt-4">
            <summary className="cursor-pointer text-sm font-medium text-pine hover:underline">Retur ke pemasok</summary>
            <p className="mt-3 text-sm text-ink/70">
                Buah yang dikembalikan ke {supplier} keluar dari stok dengan harga beli stok ini, seperti tidak jadi
                dibeli. Yang belum diretur {formatQuantity(entry.sell_by, left)}.
            </p>
            <Form
                action={`/stock-entries/${entry.id}/supplier-returns`}
                method="post"
                resetOnSuccess
                onSuccess={() => setQuantity('')}
                className="mt-4 flex flex-col gap-5"
            >
                {({ errors, processing }) => (
                    <>
                        <Field
                            label={`Jumlah (${QUANTITY_UNITS[entry.sell_by]})`}
                            name="quantity"
                            type="number"
                            inputMode="numeric"
                            min={1}
                            max={left}
                            value={quantity}
                            onChange={(event) => setQuantity(event.target.value)}
                            hint={price === null ? undefined : `${outcome} ${formatRupiah(price)}.`}
                            error={errors.quantity}
                            required
                        />
                        <Field label="Alasan" name="reason" maxLength={255} error={errors.reason} required />
                        {!entry.on_credit && <DrawerSource drawer={drawer} receiving error={errors.to_drawer} />}
                        <SubmitButton processing={processing} busyLabel="Menyimpan...">
                            Simpan retur
                        </SubmitButton>
                    </>
                )}
            </Form>
        </details>
    );
}

function ReturnItem({ entry, supplierReturn }: { entry: StockEntry; supplierReturn: SupplierReturn }) {
    const { user } = usePage<SharedProps>().props;
    const isStanding = supplierReturn.cancelled_at === null;

    return (
        <li className={`py-4 text-sm ${isStanding ? '' : 'text-ink/45'}`}>
            <div className="flex flex-wrap items-baseline justify-between gap-x-4 gap-y-1">
                <span className="font-medium">
                    {formatQuantity(entry.sell_by, -supplierReturn.quantity)}, {formatRupiah(-supplierReturn.cost)}
                </span>
                {isStanding ? <span>{describeRefund(supplierReturn)}</span> : <Badge tone="danger">Dibatalkan</Badge>}
            </div>
            <p className={`mt-1 ${isStanding ? 'text-ink/60' : ''}`}>
                {supplierReturn.note} · {supplierReturn.user_name}, {formatStoreTime(supplierReturn.created_at)}
            </p>
            {!isStanding && <p className="mt-1">Alasan batal: {supplierReturn.cancel_reason}</p>}
            {isStanding && user?.role === 'pemilik' && (
                <CancelReturnForm entry={entry} supplierReturn={supplierReturn} />
            )}
        </li>
    );
}

function CancelReturnForm({ entry, supplierReturn }: { entry: StockEntry; supplierReturn: SupplierReturn }) {
    const price = formatRupiah(-supplierReturn.cost);
    const money = supplierReturn.on_credit
        ? ` Utang ke ${entry.supplier_name} naik lagi ${price}.`
        : supplierReturn.shift_id !== null
          ? ` Uang ${price} dianggap tidak jadi masuk laci.`
          : '';

    return (
        <details className="mt-3">
            <summary className="cursor-pointer font-medium text-brick hover:underline">Batalkan retur</summary>
            <p className="mt-3 text-ink/70">
                Stok {entry.product_name} bertambah lagi {formatQuantity(entry.sell_by, -supplierReturn.quantity)}.
                {money} Pembatalan tidak bisa diurungkan.
            </p>
            <Form
                action={`/stock-entries/${entry.id}/supplier-returns/${supplierReturn.id}/cancellations`}
                method="post"
                className="mt-4 flex flex-col gap-5"
            >
                {({ errors, processing }) => (
                    <>
                        <Field label="Alasan" name="reason" maxLength={255} error={errors.reason} required />
                        <SubmitButton processing={processing} busyLabel="Membatalkan..." variant="danger">
                            Batalkan retur
                        </SubmitButton>
                    </>
                )}
            </Form>
        </details>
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
