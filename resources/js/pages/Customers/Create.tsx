import { Form } from '@inertiajs/react';

import CustomerFields from '@/components/CustomerFields';
import PageHeader from '@/components/PageHeader';
import SubmitButton from '@/components/SubmitButton';
import AppLayout from '@/layouts/AppLayout';

export default function CustomersCreate() {
    return (
        <AppLayout title="Tambah pelanggan">
            <PageHeader
                title="Tambah pelanggan"
                description="Hanya pelanggan langganan yang sudah dikenal, karena mereka boleh bayar belakangan."
                back={{ href: '/customers', label: 'Pelanggan' }}
            />

            <Form action="/customers" method="post" className="flex max-w-md flex-col gap-5">
                {({ errors, processing }) => (
                    <>
                        <CustomerFields errors={errors} />
                        <SubmitButton processing={processing}>Simpan pelanggan</SubmitButton>
                    </>
                )}
            </Form>
        </AppLayout>
    );
}
