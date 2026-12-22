import { Form } from '@inertiajs/react';

import Field from '@/components/Field';
import FormSection from '@/components/FormSection';
import PageHeader from '@/components/PageHeader';
import PinField from '@/components/PinField';
import SubmitButton from '@/components/SubmitButton';
import WageFields from '@/components/WageFields';
import AppLayout from '@/layouts/AppLayout';

export default function UsersCreate() {
    return (
        <AppLayout title="Tambah karyawan">
            <PageHeader
                title="Tambah karyawan"
                description="Berikan username dan password ini ke karyawan. Mereka bisa menggantinya sendiri di Profil."
                back={{ href: '/users', label: 'Karyawan' }}
            />

            <Form action="/users" method="post" className="flex max-w-md flex-col gap-12">
                {({ errors, processing }) => (
                    <>
                        <FormSection title="Akun">
                            <Field label="Nama lengkap" name="name" error={errors.name} autoFocus required />
                            <Field
                                label="Username, tanpa spasi"
                                name="username"
                                error={errors.username}
                                autoCapitalize="none"
                                autoComplete="off"
                                required
                            />
                            <Field
                                label="Password, minimal 8 karakter"
                                name="password"
                                type="password"
                                minLength={8}
                                autoComplete="new-password"
                                error={errors.password}
                                required
                            />
                        </FormSection>

                        <FormSection
                            title="PIN kasir offline"
                            description="Dipakai untuk masuk kasir saat internet mati. Boleh diisi nanti."
                        >
                            <PinField label="PIN, 6 angka" error={errors.pin} />
                        </FormSection>

                        <FormSection title="Upah">
                            <WageFields errors={errors} />
                        </FormSection>

                        <SubmitButton processing={processing}>Buat akun</SubmitButton>
                    </>
                )}
            </Form>
        </AppLayout>
    );
}
