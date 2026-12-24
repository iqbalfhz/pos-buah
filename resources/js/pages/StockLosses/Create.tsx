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
import type { ProductOption, SharedProps, StockLoss } from '@/types';

const WIDE_ONLY = 'hidden sm:table-cell';

type Reason = 'busuk' | 'rusak' | 'susut';

const REASON_OPTIONS: { value: Reason; label: string }[] = [
    { value: 'busuk', label: 'Busuk' },
    { value: 'rusak', label: 'Rusak' },
    { value: 'susut', label: 'Susut' },
];

interface Props {
    products: ProductOption[];
    /** Today's, newest first: everyone's for pemilik, their own for karyawan. */
    losses: StockLoss[];
}

export default function StockLossesCreate({ products, losses }: Props) {
    const { user } = usePage<SharedProps>().props;
    const [productId, setProductId] = useState('');
    const [reason, setReason] = useState<Reason | ''>('');
    const product = products.find((option) => String(option.id) === productId);

    function resetChoices() {
        setProductId('');
        setReason('');
    }

    return (
        <AppLayout title="Buah terbuang">
            <PageHeader
                title="Buah terbuang"
                description="Catat buah yang dibuang atau beratnya berkurang. Stok turun, modal rata-rata tidak berubah."
            />

            <Form
                action="/stock-losses"
                method="post"
                resetOnSuccess
                onSuccess={resetChoices}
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
                        <Field
                            label={`Jumlah (${quantityUnit(product)})`}
                            name="quantity"
                            type="number"
                            inputMode="numeric"
                            min={1}
                            error={errors.quantity}
                            required
                        />
                        <RadioPills
                            legend="Alasan"
                            name="reason"
                            options={REASON_OPTIONS}
                            value={reason}
                            onChange={setReason}
                            error={errors.reason}
                        />

                        <SubmitButton processing={processing}>Catat buah terbuang</SubmitButton>
                    </>
                )}
            </Form>

            <Section
                title="Buah terbuang hari ini"
                description={
                    user?.role === 'pemilik'
                        ? 'Yang salah bisa dibatalkan dari rinciannya, selama masih hari ini.'
                        : 'Yang Anda catat. Yang salah bisa dibatalkan dari rinciannya selama shift Anda masih buka.'
                }
            >
                {losses.length === 0 ? (
                    <EmptyState>Belum ada buah terbuang hari ini.</EmptyState>
                ) : (
                    <StockLossTable losses={losses} />
                )}
            </Section>
        </AppLayout>
    );
}

/** Cancelled discards stay on the list, faded, so nothing disappears quietly. */
function StockLossTable({ losses }: { losses: StockLoss[] }) {
    return (
        <DataTable>
            <thead>
                <tr>
                    <th>Produk</th>
                    <th className={WIDE_ONLY}>Alasan</th>
                    <th className={WIDE_ONLY}>Dicatat</th>
                    <th className="text-right">Nilai</th>
                </tr>
            </thead>
            <tbody>
                {losses.map((loss) => (
                    <StockLossRow key={loss.id} loss={loss} />
                ))}
            </tbody>
        </DataTable>
    );
}

function StockLossRow({ loss }: { loss: StockLoss }) {
    const isCancelled = loss.cancelled_at !== null;
    const recorded = `${loss.user_name}, ${formatStoreClock(loss.created_at)}`;

    return (
        <tr className={isCancelled ? 'text-ink/45' : ''}>
            <td className="whitespace-normal">
                <span className="flex flex-wrap items-center gap-2">
                    <Link href={`/stock-losses/${loss.id}`} className="font-medium text-pine hover:underline">
                        {loss.product_name}, {formatQuantity(loss.sell_by, -loss.quantity)}
                    </Link>
                    {isCancelled && <Badge tone="danger">Dibatalkan</Badge>}
                </span>
                <span className="block text-ink/60 sm:hidden">
                    {loss.reason} · {recorded}
                </span>
            </td>
            <td className={WIDE_ONLY}>{loss.reason}</td>
            <td className={WIDE_ONLY}>{recorded}</td>
            <td className={`text-right ${isCancelled ? 'line-through' : ''}`}>{formatRupiah(-loss.cost)}</td>
        </tr>
    );
}
