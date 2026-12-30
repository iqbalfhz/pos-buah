import { Form } from '@inertiajs/react';
import { useState } from 'react';

import DrawerSource from '@/components/DrawerSource';
import Field from '@/components/Field';
import FormSection from '@/components/FormSection';
import PageHeader from '@/components/PageHeader';
import RadioPills from '@/components/RadioPills';
import SubmitButton from '@/components/SubmitButton';
import TableNumberInput from '@/components/TableNumberInput';
import AppLayout from '@/layouts/AppLayout';
import { formatQuantity, formatRupiah, QUANTITY_UNITS } from '@/lib/products';
import { refundOf } from '@/lib/returns';
import { formatItemPrice, isSplit, PAYMENT_LABELS } from '@/lib/sales';
import { formatStoreTime } from '@/lib/shifts';
import type { Drawer, ReturnableItem, Sale } from '@/types';

const TITLE = 'Retur barang';
const KEPT = '0';
const DISCARDED = '1';
const FRUIT_OPTIONS = [
    { value: KEPT, label: 'Kembali ke stok' },
    { value: DISCARDED, label: 'Dibuang' },
];

interface Props {
    sale: Sale;
    /** Every line of the sale, with what is left of it. */
    items: ReturnableItem[];
    /** The sale's total less what earlier returns paid back. */
    remaining_total: number;
    /** Who owes the sale, when it is a bon. */
    customer: string | null;
    /** Pemilik choose where cash comes from. Karyawan pay it from their own drawer. */
    asks_drawer: boolean;
    /** The running shift's drawer, when pemilik choose and one is running. */
    drawer: Drawer | null;
}

export default function SalesReturnsCreate(props: Props) {
    const { sale, items, remaining_total, customer, asks_drawer, drawer } = props;
    const [quantities, setQuantities] = useState<Record<number, string>>({});
    const returnable = items.filter((item) => item.left > 0);
    const amounts = Object.fromEntries(Object.entries(quantities).map(([id, quantity]) => [id, Number(quantity)]));
    const { refund, remaining } = refundOf(items, amounts, { tax_percent: sale.tax_percent, remaining_total });

    return (
        <AppLayout title={TITLE}>
            <PageHeader
                title={TITLE}
                description={`${sale.number}, ${formatStoreTime(sale.created_at)}`}
                back={{ href: `/sales/${sale.id}`, label: 'Struk' }}
            />

            <Form action={`/sales/${sale.id}/sale-returns`} method="post" className="flex max-w-xl flex-col gap-12">
                {({ errors, processing }) => (
                    <>
                        <FormSection
                            title="Barang yang kembali"
                            description="Isi jumlah yang dikembalikan pembeli. Harga dan diskon mengikuti struk."
                        >
                            {errors.items && <span className="text-sm text-brick">{errors.items}</span>}
                            {returnable.map((item, index) => (
                                <ReturnLine
                                    key={item.id}
                                    item={item}
                                    index={index}
                                    quantity={quantities[item.id] ?? ''}
                                    onChange={(quantity) => setQuantities({ ...quantities, [item.id]: quantity })}
                                    errors={errors}
                                />
                            ))}
                        </FormSection>

                        <FormSection title="Pengembalian">
                            <RefundSummary
                                sale={sale}
                                customer={customer}
                                refund={refund}
                                remaining={remaining}
                                error={errors.refund}
                            />
                            {asks_drawer && <DrawerSource drawer={drawer} error={errors.from_drawer} />}
                            <Field
                                label="Alasan"
                                name="reason"
                                maxLength={200}
                                hint="Ikut tercetak di bukti retur."
                                error={errors.reason}
                                required
                            />
                            <SubmitButton processing={processing} busyLabel="Menyimpan...">
                                Simpan retur
                            </SubmitButton>
                        </FormSection>
                    </>
                )}
            </Form>
        </AppLayout>
    );
}

interface ReturnLineProps {
    item: ReturnableItem;
    index: number;
    quantity: string;
    onChange: (quantity: string) => void;
    errors: Record<string, string>;
}

function ReturnLine({ item, index, quantity, onChange, errors }: ReturnLineProps) {
    const [fruit, setFruit] = useState(KEPT);
    const isReturned = Number(quantity) > 0;

    return (
        <div className="flex flex-col gap-4 border-t border-ink/10 pt-5">
            <input type="hidden" name={`items[${index}][sale_item_id]`} value={item.id} />
            <div className="flex flex-wrap items-start justify-between gap-x-6 gap-y-3">
                <div>
                    <p className="font-medium">{item.product_name}</p>
                    <p className="text-sm text-ink/60 tabular-nums">
                        {formatItemPrice(item)}
                        {item.left < item.quantity && `, sisa ${formatQuantity(item.sell_by, item.left)}`}
                    </p>
                    {errors[`items.${index}.sale_item_id`] && (
                        <p className="text-sm text-brick">{errors[`items.${index}.sale_item_id`]}</p>
                    )}
                </div>
                <TableNumberInput
                    name={`items[${index}][quantity]`}
                    aria-label={`Jumlah ${item.product_name} yang kembali`}
                    suffix={QUANTITY_UNITS[item.sell_by]}
                    min={0}
                    max={item.left}
                    value={quantity}
                    onChange={(event) => onChange(event.target.value)}
                    error={errors[`items.${index}.quantity`]}
                />
            </div>
            {isReturned && (
                <RadioPills
                    legend="Buahnya"
                    name={`items[${index}][discarded]`}
                    options={FRUIT_OPTIONS}
                    value={fruit}
                    onChange={setFruit}
                    hint={fruit === DISCARDED ? 'Dicatat sebagai buah terbuang.' : undefined}
                />
            )}
        </div>
    );
}

interface RefundSummaryProps {
    sale: Sale;
    customer: string | null;
    refund: number;
    remaining: number;
    error?: string;
}

/** A split payment pays back in cash, even past its cash part. */
function moneyBack(sale: Sale): string {
    return isSplit(sale)
        ? 'Dikembalikan tunai, karena sebagian struk ini dibayar tunai.'
        : `Dikembalikan lewat ${PAYMENT_LABELS[sale.payment_method]}, seperti pembayarannya.`;
}

/** Recounted from what is left, with the receipt's tax and the Rp500 rounding. */
function RefundSummary({ sale, customer, refund, remaining, error }: RefundSummaryProps) {
    const howBack = customer ? `Bon atas nama ${customer}, jadi utangnya berkurang sebesar ini.` : moneyBack(sale);

    return (
        <div>
            <dl className="grid grid-cols-[1fr_auto] items-baseline gap-y-1 tabular-nums">
                <dt className="font-medium">{customer ? 'Utang berkurang' : 'Uang kembali'}</dt>
                <dd className="text-right font-serif text-4xl">{formatRupiah(refund)}</dd>
                <dt className="text-sm text-ink/60">Sisa total struk</dt>
                <dd className="text-right text-sm text-ink/60">{formatRupiah(remaining)}</dd>
            </dl>
            <p className="mt-2 text-sm text-ink/60">
                {howBack} Total sisa barang dihitung ulang dengan pajak dan pembulatan, jadi bisa berbeda sedikit dari
                harga barangnya.
            </p>
            {error && <p className="mt-2 text-sm text-brick">{error}</p>}
        </div>
    );
}
