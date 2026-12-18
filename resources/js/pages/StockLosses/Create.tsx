import { Form } from '@inertiajs/react';
import { useState } from 'react';

import Field from '@/components/Field';
import ProductSelect from '@/components/ProductSelect';
import RadioPills from '@/components/RadioPills';
import SubmitButton from '@/components/SubmitButton';
import AppLayout from '@/layouts/AppLayout';
import { quantityUnit } from '@/lib/products';
import type { ProductOption } from '@/types';

type Reason = 'busuk' | 'rusak' | 'susut';

const REASON_OPTIONS: { value: Reason; label: string }[] = [
    { value: 'busuk', label: 'Busuk' },
    { value: 'rusak', label: 'Rusak' },
    { value: 'susut', label: 'Susut' },
];

interface Props {
    products: ProductOption[];
}

export default function StockLossesCreate({ products }: Props) {
    const [productId, setProductId] = useState('');
    const [reason, setReason] = useState<Reason | ''>('');
    const product = products.find((option) => String(option.id) === productId);

    function resetChoices() {
        setProductId('');
        setReason('');
    }

    return (
        <AppLayout title="Buah terbuang">
            <h1 className="font-serif text-4xl">Buah terbuang</h1>
            <p className="mt-3 max-w-xl text-ink/70">
                Catat buah yang dibuang atau beratnya berkurang. Stok turun, modal rata-rata tidak berubah.
            </p>

            <Form
                action="/stock-losses"
                method="post"
                resetOnSuccess
                onSuccess={resetChoices}
                className="mt-8 flex max-w-md flex-col gap-5"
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
        </AppLayout>
    );
}
