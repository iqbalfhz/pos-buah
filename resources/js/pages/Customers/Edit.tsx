import { Form } from '@inertiajs/react';

import CheckboxField from '@/components/CheckboxField';
import CustomerFields from '@/components/CustomerFields';
import PageHeader from '@/components/PageHeader';
import SubmitButton from '@/components/SubmitButton';
import AppLayout from '@/layouts/AppLayout';
import type { Customer } from '@/types';

export default function CustomersEdit({ customer }: { customer: Customer }) {
    return (
        <AppLayout title={`Ubah ${customer.name}`}>
            <PageHeader title={customer.name} back={{ href: '/customers', label: 'Pelanggan' }} />

            <Form action={`/customers/${customer.id}`} method="put" className="flex max-w-md flex-col gap-5">
                {({ errors, processing }) => (
                    <>
                        <CustomerFields customer={customer} errors={errors} />
                        <CheckboxField
                            name="is_active"
                            label="Aktif"
                            description="Pelanggan nonaktif tidak bisa bon lagi, tapi masih bisa membayar sisa utangnya."
                            defaultChecked={customer.is_active}
                        />
                        <SubmitButton processing={processing}>Simpan</SubmitButton>
                    </>
                )}
            </Form>
        </AppLayout>
    );
}
