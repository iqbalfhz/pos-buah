import { Form } from '@inertiajs/react';

import CheckboxField from '@/components/CheckboxField';
import Field from '@/components/Field';
import FormSection from '@/components/FormSection';
import PageHeader from '@/components/PageHeader';
import PinField from '@/components/PinField';
import SubmitButton from '@/components/SubmitButton';
import WageFields from '@/components/WageFields';
import AppLayout from '@/layouts/AppLayout';
import type { User } from '@/types';

interface Props {
    account: User;
    is_own: boolean;
    shift_wage: number;
    overtime_wage: number;
}

export default function UsersEdit({ account, is_own, shift_wage, overtime_wage }: Props) {
    return (
        <AppLayout title={`Ubah akun ${account.name}`}>
            <PageHeader
                title={is_own ? 'Akun Anda' : account.name}
                description={is_own ? undefined : `@${account.username}`}
                back={{ href: '/users', label: 'Karyawan' }}
            />

            <Form action={`/users/${account.id}`} method="put" className="flex max-w-md flex-col gap-12">
                {({ errors, processing }) => (
                    <>
                        <FormSection title="Akun">
                            <Field
                                label="Nama lengkap"
                                name="name"
                                defaultValue={account.name}
                                error={errors.name}
                                required
                            />
                            <Field
                                label="Username, tanpa spasi"
                                name="username"
                                defaultValue={account.username}
                                error={errors.username}
                                autoCapitalize="none"
                                autoComplete="off"
                                required
                            />
                        </FormSection>

                        {!is_own && (
                            <FormSection
                                title="Upah"
                                description="Upah baru berlaku untuk semua shift yang belum dibayar. Bayar dulu gajinya kalau shift lama memakai upah lama."
                            >
                                <WageFields shiftWage={shift_wage} overtimeWage={overtime_wage} errors={errors} />
                            </FormSection>
                        )}

                        <FormSection
                            title="Password dan PIN"
                            description={`Kosongkan kalau tidak diganti.${is_own ? '' : ' Password baru membuat karyawan ini keluar dan harus login lagi.'}`}
                        >
                            <Field
                                label="Password baru, minimal 8 karakter"
                                name="password"
                                type="password"
                                minLength={8}
                                autoComplete="new-password"
                                error={errors.password}
                            />
                            {is_own && (
                                <Field
                                    label="Password sekarang, kalau password atau PIN diganti"
                                    name="current_password"
                                    type="password"
                                    autoComplete="current-password"
                                    error={errors.current_password}
                                />
                            )}
                            <PinField label="PIN baru, 6 angka" error={errors.pin} />
                        </FormSection>

                        {!is_own && (
                            <CheckboxField
                                name="is_active"
                                label="Akun aktif"
                                description="Akun nonaktif langsung keluar dan tidak bisa login. Transaksi lamanya tetap ada."
                                defaultChecked={account.is_active}
                            />
                        )}

                        <SubmitButton processing={processing}>Simpan</SubmitButton>
                    </>
                )}
            </Form>
        </AppLayout>
    );
}
