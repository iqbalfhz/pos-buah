import { Form, Link, usePage } from '@inertiajs/react';
import { useState } from 'react';

import Badge from '@/components/Badge';
import DataTable from '@/components/DataTable';
import EmptyState from '@/components/EmptyState';
import Field from '@/components/Field';
import PageHeader from '@/components/PageHeader';
import ProductSelect from '@/components/ProductSelect';
import RadioPills from '@/components/RadioPills';
import Section from '@/components/Section';
import SubmitButton from '@/components/SubmitButton';
import AppLayout from '@/layouts/AppLayout';
import { formatQuantity, formatRupiah, quantityUnit } from '@/lib/products';
import { formatStoreClock } from '@/lib/shifts';
import type { ProductOption, SharedProps, StockEntry, StockPayment, SupplierOption } from '@/types';

const WIDE_ONLY = 'hidden sm:table-cell';

const PAYMENT_OPTIONS: { value: StockPayment; label: string }[] = [
    { value: 'lunas', label: 'Lunas' },
    { value: 'tempo', label: 'Belum dibayar (tempo)' },
];

interface Props {
    products: ProductOption[];
    /** Active suppliers, by name. */
    suppliers: SupplierOption[];
    /** Today's, newest first: everyone's for pemilik, their own for karyawan. */
    entries: StockEntry[];
}

export default function StockEntriesCreate({ products, suppliers, entries }: Props) {
    const { user } = usePage<SharedProps>().props;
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
                        <Field
                            label="Ongkos angkut (Rp)"
                            name="transport_cost"
                            type="number"
                            inputMode="numeric"
                            min={0}
                            hint="Ongkir atau upah kuli untuk buah ini, boleh kosong. Masuk ke modal, tidak jadi utang ke pemasok."
                            error={errors.transport_cost}
                        />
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

            <Section
                title="Stok masuk hari ini"
                description={
                    user?.role === 'pemilik'
                        ? 'Yang salah bisa dibatalkan dari rinciannya.'
                        : 'Yang Anda catat. Yang salah bisa dibatalkan dari rinciannya selama shift Anda masih buka.'
                }
            >
                {entries.length === 0 ? (
                    <EmptyState>Belum ada stok masuk hari ini.</EmptyState>
                ) : (
                    <StockEntryTable entries={entries} />
                )}
            </Section>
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

/** Cancelled entries stay on the list, faded, so nothing disappears quietly. */
function StockEntryTable({ entries }: { entries: StockEntry[] }) {
    return (
        <DataTable>
            <thead>
                <tr>
                    <th>Produk</th>
                    <th className={WIDE_ONLY}>Pemasok</th>
                    <th className={WIDE_ONLY}>Dicatat</th>
                    <th className="text-right">Harga beli</th>
                </tr>
            </thead>
            <tbody>
                {entries.map((entry) => (
                    <StockEntryRow key={entry.id} entry={entry} />
                ))}
            </tbody>
        </DataTable>
    );
}

function StockEntryRow({ entry }: { entry: StockEntry }) {
    const isCancelled = entry.cancelled_at !== null;
    const supplier = entry.on_credit ? `${entry.supplier_name}, tempo` : entry.supplier_name;
    const recorded = `${entry.user_name}, ${formatStoreClock(entry.created_at)}`;

    return (
        <tr className={isCancelled ? 'text-ink/45' : ''}>
            <td className="whitespace-normal">
                <span className="flex flex-wrap items-center gap-2">
                    <Link href={`/stock-entries/${entry.id}`} className="font-medium text-pine hover:underline">
                        {entry.product_name}, {formatQuantity(entry.sell_by, entry.quantity)}
                    </Link>
                    {isCancelled && <Badge tone="danger">Dibatalkan</Badge>}
                </span>
                <span className="block text-ink/60 sm:hidden">
                    {supplier} · {recorded}
                </span>
            </td>
            <td className={WIDE_ONLY}>{supplier}</td>
            <td className={WIDE_ONLY}>{recorded}</td>
            <td className={`text-right ${isCancelled ? 'line-through' : ''}`}>
                {formatRupiah(entry.cost)}
                {entry.transport_cost > 0 && (
                    <span className="block text-ink/60">+ ongkos {formatRupiah(entry.transport_cost)}</span>
                )}
            </td>
        </tr>
    );
}
