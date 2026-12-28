import { Form, usePage } from '@inertiajs/react';
import { Plus, Trash2 } from 'lucide-react';
import { useRef, useState } from 'react';

import Field from '@/components/Field';
import FormSection from '@/components/FormSection';
import PageHeader from '@/components/PageHeader';
import ProductSelect from '@/components/ProductSelect';
import RadioPills from '@/components/RadioPills';
import SubmitButton from '@/components/SubmitButton';
import TextArea from '@/components/TextArea';
import AppLayout from '@/layouts/AppLayout';
import { buttonClass } from '@/lib/buttons';
import { cartOf, type OrderRow } from '@/lib/orders';
import { priceCart } from '@/lib/pricing';
import { formatRupiah, quantityUnit } from '@/lib/products';
import { MONEY_OPTIONS } from '@/lib/sales';
import type { CashierProduct, PaymentMethod, Settings, SharedProps, User } from '@/types';

const TITLE = 'Catat pesanan';
const FIRST_ROW: OrderRow[] = [{ key: 0, productId: '', quantity: '', discount: '' }];

interface Props {
    products: CashierProduct[];
    settings: Settings;
    today: string;
    /** A cash deposit goes in the drawer of the cashier's open shift. */
    has_shift: boolean;
}

export default function OrdersCreate({ products, settings, today, has_shift }: Props) {
    const { user } = usePage<SharedProps & { user: User }>().props;
    const [rows, setRows] = useState(FIRST_ROW);
    const [deposit, setDeposit] = useState('');
    const [depositMethod, setDepositMethod] = useState<Exclude<PaymentMethod, 'bon'> | ''>('');
    const nextKey = useRef(FIRST_ROW.length);

    const cart = priceCart(cartOf(rows, products), settings.tax_percent);
    const depositAmount = Number(deposit);
    const canDiscount = user.role === 'pemilik' || settings.max_discount_percent > 0;

    function addRow() {
        setRows([...rows, { key: nextKey.current++, productId: '', quantity: '', discount: '' }]);
    }

    function removeRow(key: number) {
        setRows(rows.filter((row) => row.key !== key));
    }

    function changeRow(key: number, change: Partial<Omit<OrderRow, 'key'>>) {
        setRows(rows.map((row) => (row.key === key ? { ...row, ...change } : row)));
    }

    return (
        <AppLayout title={TITLE}>
            <PageHeader
                title={TITLE}
                description="Harga, diskon, dan pajak dikunci hari ini. Saat diambil, pemesan membayar sisanya tanpa hitung ulang."
                back={{ href: '/orders', label: 'Pesanan' }}
            />

            <Form action="/orders" method="post" className="flex max-w-xl flex-col gap-12">
                {({ errors, processing }) => (
                    <>
                        <FormSection title="Pemesan">
                            <Field
                                label="Nama"
                                name="customer_name"
                                maxLength={100}
                                error={errors.customer_name}
                                autoFocus
                                required
                            />
                            <Field
                                label="Nomor WhatsApp"
                                name="phone"
                                type="tel"
                                inputMode="tel"
                                autoComplete="off"
                                maxLength={30}
                                hint="Boleh dikosongkan. Untuk mengirim bukti pesanan."
                                error={errors.phone}
                            />
                            <Field
                                label="Tanggal ambil"
                                name="pickup_on"
                                type="date"
                                min={today}
                                error={errors.pickup_on}
                                required
                            />
                            <TextArea label="Catatan" name="note" rows={2} maxLength={255} error={errors.note} />
                        </FormSection>

                        <FormSection title="Isi pesanan">
                            {errors.items && <span className="text-sm text-brick">{errors.items}</span>}
                            {rows.map((row, index) => (
                                <OrderRowFields
                                    key={row.key}
                                    row={row}
                                    index={index}
                                    products={products}
                                    canDiscount={canDiscount}
                                    canRemove={rows.length > 1}
                                    errors={errors}
                                    onChange={(change) => changeRow(row.key, change)}
                                    onRemove={() => removeRow(row.key)}
                                />
                            ))}
                            <button type="button" onClick={addRow} className={`self-start ${buttonClass('secondary')}`}>
                                <Plus size={16} aria-hidden />
                                Tambah produk
                            </button>
                        </FormSection>

                        <FormSection title="DP">
                            <dl className="grid grid-cols-[1fr_auto] items-baseline gap-y-1 tabular-nums">
                                <dt className="font-medium">
                                    Total
                                    {settings.tax_percent > 0 && (
                                        <span className="block text-sm font-normal text-ink/60">
                                            Termasuk pajak {settings.tax_percent}%
                                        </span>
                                    )}
                                </dt>
                                <dd className="text-right font-serif text-4xl">{formatRupiah(cart.total)}</dd>
                            </dl>
                            <Field
                                label="DP (Rp)"
                                name="deposit"
                                type="number"
                                inputMode="numeric"
                                min={0}
                                max={cart.total}
                                value={deposit}
                                onChange={(event) => setDeposit(event.target.value)}
                                hint={`Boleh 0 sampai lunas. Sisa saat diambil ${formatRupiah(Math.max(0, cart.total - depositAmount))}.`}
                                error={errors.deposit}
                            />
                            {depositAmount > 0 && (
                                <RadioPills
                                    legend="DP dibayar dengan"
                                    name="deposit_method"
                                    options={MONEY_OPTIONS}
                                    value={depositMethod}
                                    onChange={setDepositMethod}
                                    hint={
                                        has_shift
                                            ? undefined
                                            : 'Tunai bisa diterima setelah buka shift, karena uangnya masuk laci.'
                                    }
                                    error={errors.deposit_method}
                                />
                            )}
                        </FormSection>

                        <SubmitButton processing={processing}>Simpan dan cetak bukti</SubmitButton>
                    </>
                )}
            </Form>
        </AppLayout>
    );
}

interface OrderRowFieldsProps {
    row: OrderRow;
    index: number;
    products: CashierProduct[];
    canDiscount: boolean;
    canRemove: boolean;
    errors: Record<string, string>;
    onChange: (change: Partial<Omit<OrderRow, 'key'>>) => void;
    onRemove: () => void;
}

function OrderRowFields(props: OrderRowFieldsProps) {
    const { row, index, products, canDiscount, canRemove, errors, onChange, onRemove } = props;
    const product = products.find((option) => String(option.id) === row.productId);

    return (
        <div className="grid grid-cols-[minmax(0,1fr)_minmax(0,1fr)_auto] items-start gap-3 sm:grid-cols-[minmax(0,1fr)_7rem_7rem_auto]">
            {/* On a phone the product takes its own line, so its name isn't cut off. */}
            <div className="col-span-full sm:col-span-1">
                <ProductSelect
                    label="Produk"
                    name={`items[${index}][product_id]`}
                    products={products}
                    value={row.productId}
                    onChange={(productId) => onChange({ productId })}
                    error={errors[`items.${index}.product_id`]}
                />
            </div>
            <Field
                label={`Jumlah (${quantityUnit(product)})`}
                name={`items[${index}][quantity]`}
                type="number"
                inputMode="numeric"
                min={1}
                value={row.quantity}
                onChange={(event) => onChange({ quantity: event.target.value })}
                error={errors[`items.${index}.quantity`]}
                required
            />
            {canDiscount ? (
                <Field
                    label="Diskon (Rp)"
                    name={`items[${index}][discount]`}
                    type="number"
                    inputMode="numeric"
                    min={0}
                    value={row.discount}
                    onChange={(event) => onChange({ discount: event.target.value })}
                    error={errors[`items.${index}.discount`]}
                />
            ) : (
                <span />
            )}
            <button
                type="button"
                onClick={onRemove}
                disabled={!canRemove}
                aria-label="Hapus produk ini"
                title="Hapus produk ini"
                className="mt-7 rounded-full p-3 text-ink/50 transition-colors hover:bg-brick/10 hover:text-brick disabled:invisible"
            >
                <Trash2 size={18} aria-hidden />
            </button>
        </div>
    );
}
