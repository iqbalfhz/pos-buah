import { Form } from '@inertiajs/react';
import { useState } from 'react';

import Field from '@/components/Field';
import ProductSelect from '@/components/ProductSelect';
import SubmitButton from '@/components/SubmitButton';
import AppLayout from '@/layouts/AppLayout';
import { quantityUnit } from '@/lib/products';
import type { ProductOption } from '@/types';

interface Props {
    products: ProductOption[];
}

export default function StockEntriesCreate({ products }: Props) {
    const [productId, setProductId] = useState('');
    const product = products.find((option) => String(option.id) === productId);

    return (
        <AppLayout title="Stok masuk">
            <h1 className="font-serif text-4xl">Stok masuk</h1>
            <p className="mt-3 max-w-xl text-ink/70">
                Catat buah atau paket yang baru datang. Buah timbang ditulis dalam gram, misalnya 10000 untuk 10 kg.
            </p>

            <Form
                action="/stock-entries"
                method="post"
                resetOnSuccess
                onSuccess={() => setProductId('')}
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
                        <Field
                            label="Total harga beli (Rp)"
                            name="cost"
                            type="number"
                            inputMode="numeric"
                            min={0}
                            error={errors.cost}
                            required
                        />
                        <Field
                            label="Nama pemasok"
                            name="supplier_name"
                            maxLength={255}
                            error={errors.supplier_name}
                            required
                        />

                        <SubmitButton processing={processing}>Catat stok masuk</SubmitButton>
                    </>
                )}
            </Form>
        </AppLayout>
    );
}
