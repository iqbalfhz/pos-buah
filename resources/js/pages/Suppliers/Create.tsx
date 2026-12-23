import { Form } from '@inertiajs/react';

import PageHeader from '@/components/PageHeader';
import SubmitButton from '@/components/SubmitButton';
import SupplierFields from '@/components/SupplierFields';
import AppLayout from '@/layouts/AppLayout';

export default function SuppliersCreate() {
    return (
        <AppLayout title="Tambah pemasok">
            <PageHeader
                title="Tambah pemasok"
                description="Setelah ditambahkan, pemasok ini bisa dipilih semua kasir di Stok masuk."
                back={{ href: '/suppliers', label: 'Pemasok' }}
            />

            <Form action="/suppliers" method="post" className="flex max-w-md flex-col gap-5">
                {({ errors, processing }) => (
                    <>
                        <SupplierFields errors={errors} />
                        <SubmitButton processing={processing}>Simpan pemasok</SubmitButton>
                    </>
                )}
            </Form>
        </AppLayout>
    );
}
