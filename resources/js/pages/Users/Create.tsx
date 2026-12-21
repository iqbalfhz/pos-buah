import { Form } from '@inertiajs/react';

import Field from '@/components/Field';
import PinField from '@/components/PinField';
import SubmitButton from '@/components/SubmitButton';
import WageFields from '@/components/WageFields';
import AppLayout from '@/layouts/AppLayout';

export default function UsersCreate() {
    return (
        <AppLayout title="Tambah karyawan">
            <h1 className="font-serif text-4xl">Tambah karyawan</h1>

            <Form action="/users" method="post" className="mt-8 flex max-w-md flex-col gap-5">
                {({ errors, processing }) => (
                    <>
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
                        <PinField label="PIN 6 angka untuk login offline (boleh menyusul)" error={errors.pin} />
                        <WageFields errors={errors} />

                        <SubmitButton processing={processing}>Buat akun</SubmitButton>
                    </>
                )}
            </Form>
        </AppLayout>
    );
}
