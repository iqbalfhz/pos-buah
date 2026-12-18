import { Form } from '@inertiajs/react';

import Field from '@/components/Field';
import SubmitButton from '@/components/SubmitButton';
import AppLayout from '@/layouts/AppLayout';
import { SELL_BY_LABELS } from '@/lib/products';
import type { Product } from '@/types';

interface Props {
    product: Product;
}

export default function ProductsEdit({ product }: Props) {
    return (
        <AppLayout title={`Ubah ${product.name}`}>
            <h1 className="font-serif text-4xl">Ubah produk</h1>

            <Form action={`/products/${product.id}`} method="put" className="mt-8 flex max-w-md flex-col gap-5">
                {({ errors, processing }) => (
                    <>
                        <Field label="Nama" name="name" defaultValue={product.name} error={errors.name} required />

                        <p className="text-sm text-ink/60">
                            Cara jual: {SELL_BY_LABELS[product.sell_by]}. Tidak bisa diganti. Harga diubah di halaman
                            Harga.
                        </p>

                        <label className="flex items-start gap-3">
                            <input
                                type="checkbox"
                                name="is_active"
                                value="1"
                                defaultChecked={product.is_active}
                                className="mt-1 size-4 accent-pine"
                            />
                            <span>
                                <span className="font-medium">Aktif dijual</span>
                                <span className="block text-sm text-ink/60">
                                    Produk nonaktif tidak tampil di halaman Harga dan di layar kasir.
                                </span>
                            </span>
                        </label>

                        <SubmitButton processing={processing}>Simpan</SubmitButton>
                    </>
                )}
            </Form>
        </AppLayout>
    );
}
