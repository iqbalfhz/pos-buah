import { Form, Link, usePage } from '@inertiajs/react';
import { useState } from 'react';

import Field from '@/components/Field';
import PageHeader from '@/components/PageHeader';
import ProductSelect from '@/components/ProductSelect';
import RadioPills from '@/components/RadioPills';
import SubmitButton from '@/components/SubmitButton';
import AppLayout from '@/layouts/AppLayout';
import { quantityUnit } from '@/lib/products';
import type { ProductOption, SharedProps, StockPayment, SupplierOption } from '@/types';

const PAYMENT_OPTIONS: { value: StockPayment; label: string }[] = [
    { value: 'lunas', label: 'Lunas' },
    { value: 'tempo', label: 'Belum dibayar (tempo)' },
];

interface Props {
    products: ProductOption[];
    /** Active suppliers, by name. */
    suppliers: SupplierOption[];
}

export default function StockEntriesCreate({ products, suppliers }: Props) {
    const [productId, setProductId] = useState('');
    const [payment, setPayment] = useState<StockPayment>('lunas');
    const product = products.find((option) => String(option.id) === productId);

    return (
        <AppLayout title="Stok masuk">
            <PageHeader
                title="Stok masuk"
                description="Catat buah atau paket yang baru datang. Buah timbang ditulis dalam gram, misalnya 10000 untuk 10 kg."
            />

            <Form
                action="/stock-entries"
                method="post"
                resetOnSuccess
                onSuccess={() => {
                    setProductId('');
                    setPayment('lunas');
                }}
                className="flex max-w-md flex-col gap-5"
            >
                {({ errors, processing }) => (
                    <>
                        <ProductSelect
                            label="Produk"
                            name="product_id"
                            products={products}
                            value={productId}
                            onChange={setProductId}
                            error={errors.product_id}
                        />
                        <div className="grid gap-5 sm:grid-cols-2">
                            <Field
                                label={`Jumlah (${quantityUnit(product)})`}
                                name="quantity"
                                type="number"
                                inputMode="numeric"
                                min={1}
                                error={errors.quantity}
                                required
                            />
                            <Field
                                label="Total harga beli (Rp)"
                                name="cost"
                                type="number"
                                inputMode="numeric"
                                min={0}
                                error={errors.cost}
                                required
                            />
                        </div>
                        <SupplierSelect suppliers={suppliers} error={errors.supplier_id} />
                        <RadioPills
                            legend="Pembayaran"
                            name="payment"
                            options={PAYMENT_OPTIONS}
                            value={payment}
                            onChange={setPayment}
                            hint={
                                payment === 'tempo'
                                    ? 'Harga belinya jadi utang toko ke pemasok ini, sampai pemilik mencatat pembayarannya.'
                                    : undefined
                            }
                            error={errors.payment}
                        />

                        <SubmitButton processing={processing}>Catat stok masuk</SubmitButton>
                    </>
                )}
            </Form>
        </AppLayout>
    );
}

function SupplierSelect({ suppliers, error }: { suppliers: SupplierOption[]; error?: string }) {
    const { user } = usePage<SharedProps>().props;

    return (
        <label className="flex flex-col gap-1.5">
            <span className="text-sm font-medium">Pemasok</span>
            <select
                name="supplier_id"
                defaultValue=""
                aria-invalid={error ? true : undefined}
                className="rounded-md bg-ink/[0.06] px-4 py-3 outline-none focus:bg-ink/[0.09] focus:ring-2 focus:ring-pine/40"
                required
            >
                <option value="" disabled>
                    Pilih pemasok
                </option>
                {suppliers.map((supplier) => (
                    <option key={supplier.id} value={supplier.id}>
                        {supplier.name}
                    </option>
                ))}
            </select>
            <span className="text-sm text-ink/60">
                {user?.role === 'pemilik' ? (
                    <>
                        Pemasok baru ditambahkan di halaman{' '}
                        <Link href="/suppliers/create" className="font-medium text-pine hover:underline">
                            Pemasok
                        </Link>
                        .
                    </>
                ) : (
                    'Pemasok belum ada di daftar? Minta pemilik menambahkannya.'
                )}
            </span>
            {error && <span className="text-sm text-brick">{error}</span>}
        </label>
    );
}
