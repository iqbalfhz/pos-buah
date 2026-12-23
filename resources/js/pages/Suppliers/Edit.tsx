import { Form } from '@inertiajs/react';

import CheckboxField from '@/components/CheckboxField';
import PageHeader from '@/components/PageHeader';
import SubmitButton from '@/components/SubmitButton';
import SupplierFields from '@/components/SupplierFields';
import AppLayout from '@/layouts/AppLayout';
import type { Supplier } from '@/types';

export default function SuppliersEdit({ supplier }: { supplier: Supplier }) {
    return (
        <AppLayout title={`Ubah ${supplier.name}`}>
            <PageHeader title={supplier.name} back={{ href: '/suppliers', label: 'Pemasok' }} />

            <Form action={`/suppliers/${supplier.id}`} method="put" className="flex max-w-md flex-col gap-5">
                {({ errors, processing }) => (
                    <>
                        <SupplierFields supplier={supplier} errors={errors} />
                        <CheckboxField
                            name="is_active"
                            label="Aktif"
                            description="Pemasok nonaktif tidak bisa dipilih di Stok masuk, tapi utangnya masih bisa dibayar."
                            defaultChecked={supplier.is_active}
                        />
                        <SubmitButton processing={processing}>Simpan</SubmitButton>
                    </>
                )}
            </Form>
        </AppLayout>
    );
}
