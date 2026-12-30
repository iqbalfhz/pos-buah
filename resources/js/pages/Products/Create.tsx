import { Form } from '@inertiajs/react';
import { useState } from 'react';

import Field from '@/components/Field';
import PageHeader from '@/components/PageHeader';
import RadioPills from '@/components/RadioPills';
import QuickCodeField from '@/components/QuickCodeField';
import ShelfLifeField from '@/components/ShelfLifeField';
import SubmitButton from '@/components/SubmitButton';
import AppLayout from '@/layouts/AppLayout';
import { PRICE_UNITS, SELL_BY_LABELS } from '@/lib/products';
import type { SellBy } from '@/types';

const SELL_BY_OPTIONS = (['berat', 'paket'] as const).map((value) => ({ value, label: SELL_BY_LABELS[value] }));

export default function ProductsCreate() {
    const [sellBy, setSellBy] = useState<SellBy>('berat');

    return (
        <AppLayout title="Tambah produk">
            <PageHeader
                title="Tambah produk"
                description="Stok awalnya nol. Catat lewat Stok masuk setelah produk dibuat."
                back={{ href: '/products', label: 'Produk' }}
            />

            <Form action="/products" method="post" className="flex max-w-md flex-col gap-5">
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

                        <QuickCodeField error={errors.code} />
                        <ShelfLifeField error={errors.shelf_life_days} />

                        <SubmitButton processing={processing}>Simpan produk</SubmitButton>
                    </>
                )}
            </Form>
        </AppLayout>
    );
}
