import { Form } from '@inertiajs/react';
import { useState } from 'react';

import Field from '@/components/Field';
import RadioPills from '@/components/RadioPills';
import SubmitButton from '@/components/SubmitButton';
import AppLayout from '@/layouts/AppLayout';
import { PRICE_UNITS, SELL_BY_LABELS } from '@/lib/products';
import type { SellBy } from '@/types';

const SELL_BY_OPTIONS = (['berat', 'paket'] as const).map((value) => ({ value, label: SELL_BY_LABELS[value] }));

export default function ProductsCreate() {
    const [sellBy, setSellBy] = useState<SellBy>('berat');

    return (
        <AppLayout title="Tambah produk">
            <h1 className="font-serif text-4xl">Tambah produk</h1>

            <Form action="/products" method="post" className="mt-8 flex max-w-md flex-col gap-5">
                {({ errors, processing }) => (
                    <>
                        <Field label="Nama" name="name" error={errors.name} autoFocus required />

                        <RadioPills
                            legend="Cara jual"
                            name="sell_by"
                            options={SELL_BY_OPTIONS}
                            value={sellBy}
                            onChange={setSellBy}
                            hint="Tidak bisa diganti setelah produk dibuat."
                            error={errors.sell_by}
                        />

                        <Field
                            label={`Harga eceran per ${PRICE_UNITS[sellBy]} (Rp)`}
                            name="price"
                            type="number"
                            inputMode="numeric"
                            min={1}
                            error={errors.price}
                            required
                        />

                        {sellBy === 'berat' && (
                            <p className="text-sm text-ink/60">Harga grosir bisa diisi nanti di halaman Harga.</p>
                        )}

                        <SubmitButton processing={processing}>Simpan produk</SubmitButton>
                    </>
                )}
            </Form>
        </AppLayout>
    );
}
