import { Form } from '@inertiajs/react';

import CheckboxField from '@/components/CheckboxField';
import Field from '@/components/Field';
import PageHeader from '@/components/PageHeader';
import QuickCodeField from '@/components/QuickCodeField';
import ShelfLifeField from '@/components/ShelfLifeField';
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
            <PageHeader
                title={product.name}
                description={`Cara jual: ${SELL_BY_LABELS[product.sell_by]}, tidak bisa diganti. Harga diubah di halaman Harga.`}
                back={{ href: '/products', label: 'Produk' }}
            />

            <Form action={`/products/${product.id}`} method="put" className="flex max-w-md flex-col gap-5">
                {({ errors, processing }) => (
                    <>
                        <Field label="Nama" name="name" defaultValue={product.name} error={errors.name} required />
                        <QuickCodeField defaultValue={product.code} error={errors.code} />
                        <ShelfLifeField defaultValue={product.shelf_life_days} error={errors.shelf_life_days} />
                        <CheckboxField
                            name="is_active"
                            label="Aktif dijual"
                            description="Produk nonaktif tidak tampil di halaman Harga dan di layar kasir."
                            defaultChecked={product.is_active}
                        />
                        <SubmitButton processing={processing}>Simpan</SubmitButton>
                    </>
                )}
            </Form>
        </AppLayout>
    );
}
