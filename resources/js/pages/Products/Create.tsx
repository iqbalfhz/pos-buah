import { Form } from '@inertiajs/react';
import { useState } from 'react';

import Field from '@/components/Field';
import SubmitButton from '@/components/SubmitButton';
import AppLayout from '@/layouts/AppLayout';
import { PRICE_UNITS, SELL_BY_LABELS } from '@/lib/products';
import type { SellBy } from '@/types';

const SELL_BY_OPTIONS: SellBy[] = ['berat', 'paket'];

export default function ProductsCreate() {
    const [sellBy, setSellBy] = useState<SellBy>('berat');

    return (
        <AppLayout title="Tambah produk">
            <h1 className="font-serif text-4xl">Tambah produk</h1>

            <Form action="/products" method="post" className="mt-8 flex max-w-md flex-col gap-5">
                {({ errors, processing }) => (
                    <>
                        <Field label="Nama" name="name" error={errors.name} autoFocus required />

                        <fieldset className="flex flex-col gap-1.5">
                            <legend className="text-sm font-medium">Cara jual</legend>
                            <div className="mt-1.5 flex gap-2">
                                {SELL_BY_OPTIONS.map((option) => (
                                    <label
                                        key={option}
                                        className="cursor-pointer rounded-full bg-ink/[0.06] px-4 py-2 text-sm has-checked:bg-ink has-checked:text-paper"
                                    >
                                        <input
                                            type="radio"
                                            name="sell_by"
                                            value={option}
                                            checked={sellBy === option}
                                            onChange={() => setSellBy(option)}
                                            className="sr-only"
                                        />
                                        {SELL_BY_LABELS[option]}
                                    </label>
                                ))}
                            </div>
                            <span className="text-sm text-ink/60">Tidak bisa diganti setelah produk dibuat.</span>
                            {errors.sell_by && <span className="text-sm text-brick">{errors.sell_by}</span>}
                        </fieldset>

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
