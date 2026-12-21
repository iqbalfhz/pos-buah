import { Form } from '@inertiajs/react';

import Field from '@/components/Field';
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
            <h1 className="font-serif text-4xl">{is_own ? 'Akun Anda' : `Akun ${account.name}`}</h1>

            <Form action={`/users/${account.id}`} method="put" className="mt-8 flex max-w-md flex-col gap-5">
                {({ errors, processing }) => (
                    <>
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
                        {!is_own && (
                            <>
                                <WageFields shiftWage={shift_wage} overtimeWage={overtime_wage} errors={errors} />
                                <p className="text-sm text-ink/60">
                                    Upah baru berlaku untuk semua shift yang belum dibayar. Bayar dulu gajinya kalau
                                    shift lama memakai upah lama.
                                </p>
                            </>
                        )}

                        <p className="mt-3 text-sm text-ink/60">
                            Kosongkan password dan PIN kalau tidak diganti.
                            {!is_own && ' Password baru membuat karyawan ini keluar dan harus login lagi.'}
                        </p>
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
                                label="Password sekarang, kalau password diganti"
                                name="current_password"
                                type="password"
                                autoComplete="current-password"
                                error={errors.current_password}
                            />
                        )}
                        <PinField label="PIN baru, 6 angka" error={errors.pin} />

                        {!is_own && (
                            <label className="flex items-start gap-3">
                                <input
                                    type="checkbox"
                                    name="is_active"
                                    value="1"
                                    defaultChecked={account.is_active}
                                    className="mt-1 size-4 accent-pine"
                                />
                                <span>
                                    <span className="font-medium">Akun aktif</span>
                                    <span className="block text-sm text-ink/60">
                                        Akun nonaktif langsung keluar dan tidak bisa login. Transaksi lamanya tetap ada.
                                    </span>
                                </span>
                            </label>
                        )}

                        <SubmitButton processing={processing}>Simpan</SubmitButton>
                    </>
                )}
            </Form>
        </AppLayout>
    );
}
