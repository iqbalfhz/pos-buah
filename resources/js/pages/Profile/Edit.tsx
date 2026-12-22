import { Form, usePage } from '@inertiajs/react';

import Field from '@/components/Field';
import FormSection from '@/components/FormSection';
import PageHeader from '@/components/PageHeader';
import PinField from '@/components/PinField';
import SubmitButton from '@/components/SubmitButton';
import AppLayout from '@/layouts/AppLayout';
import { initials } from '@/lib/dashboard';
import { formatStoreTime } from '@/lib/shifts';
import { ROLE_LABELS } from '@/lib/users';
import type { SharedProps, User } from '@/types';

const SECRET_FIELDS = ['current_password', 'password', 'password_confirmation', 'pin', 'pin_confirmation'];

export default function ProfileEdit() {
    const { user } = usePage<SharedProps & { user: User }>().props;

    return (
        <AppLayout title="Profil">
            <PageHeader title="Profil" description="Nama, password, dan PIN akun Anda sendiri." />

            <div className="grid gap-10 lg:grid-cols-[17rem_minmax(0,1fr)] lg:items-start lg:gap-12">
                <Identity user={user} />

                <Form
                    action="/profile"
                    method="put"
                    resetOnSuccess={SECRET_FIELDS}
                    className="flex max-w-md flex-col gap-12"
                >
                    {({ errors, processing }) => (
                        <>
                            <FormSection title="Data diri">
                                <Field
                                    label="Nama lengkap"
                                    name="name"
                                    defaultValue={user.name}
                                    maxLength={255}
                                    error={errors.name}
                                    required
                                />
                            </FormSection>

                            <FormSection
                                title="Password"
                                description="Kosongkan kalau tidak diganti. Perangkat ini tetap masuk, perangkat lain yang memakai akun Anda akan keluar."
                            >
                                <Field
                                    label="Password baru, minimal 8 karakter"
                                    name="password"
                                    type="password"
                                    minLength={8}
                                    autoComplete="new-password"
                                    error={errors.password}
                                />
                                <Field
                                    label="Ulangi password baru"
                                    name="password_confirmation"
                                    type="password"
                                    minLength={8}
                                    autoComplete="new-password"
                                />
                            </FormSection>

                            <FormSection
                                title="PIN kasir offline"
                                description="Dipakai untuk masuk kasir saat internet mati. Kosongkan kalau tidak diganti."
                            >
                                <div className="grid gap-5 sm:grid-cols-2">
                                    <PinField label="PIN baru, 6 angka" error={errors.pin} />
                                    <PinField label="Ulangi PIN baru" name="pin_confirmation" />
                                </div>
                            </FormSection>

                            <FormSection
                                title="Konfirmasi"
                                description="Wajib diisi kalau password atau PIN diganti, supaya orang lain tidak bisa mengambil alih akun dari perangkat yang lupa dikeluarkan."
                            >
                                <Field
                                    label="Password sekarang"
                                    name="current_password"
                                    type="password"
                                    autoComplete="current-password"
                                    error={errors.current_password}
                                />
                            </FormSection>

                            <SubmitButton processing={processing}>Simpan profil</SubmitButton>
                        </>
                    )}
                </Form>
            </div>
        </AppLayout>
    );
}

function Identity({ user }: { user: User }) {
    return (
        <section className="rounded-xl bg-white/70 p-6 ring-1 ring-ink/10 lg:sticky lg:top-24">
            <div className="flex items-center gap-4 lg:block">
                <span className="grid size-16 shrink-0 place-items-center rounded-full bg-pine-deep text-xl font-semibold text-paper">
                    {initials(user.name)}
                </span>
                <div className="min-w-0 lg:mt-4">
                    <p className="font-serif text-2xl leading-tight">{user.name}</p>
                    <p className="text-ink/60">@{user.username}</p>
                </div>
            </div>

            <dl className="mt-6 flex flex-col gap-3 border-t border-ink/10 pt-5 text-sm">
                <div>
                    <dt className="text-ink/60">Peran</dt>
                    <dd className="font-medium">{ROLE_LABELS[user.role]}</dd>
                </div>
                <div>
                    <dt className="text-ink/60">PIN offline</dt>
                    <dd className="font-medium">
                        {user.pin_set_at ? `Diganti ${formatStoreTime(user.pin_set_at)}` : 'Belum diatur'}
                    </dd>
                </div>
            </dl>

            <p className="mt-5 text-sm text-ink/60">Username dan peran diatur pemilik di halaman Karyawan.</p>
        </section>
    );
}
