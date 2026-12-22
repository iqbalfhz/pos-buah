import { Form, Head } from '@inertiajs/react';

import Field from '@/components/Field';
import Notice from '@/components/Notice';
import OfflineStatus from '@/components/OfflineStatus';
import SubmitButton from '@/components/SubmitButton';
import { CASHIER_SCREEN } from '@/lib/sales';

interface Props {
    name: string;
    status: string | null;
    store: { address: string | null; phone: string | null };
}

export default function Login({ name, status, store }: Props) {
    return (
        <>
            <Head title="Masuk" />

            <div className="grid min-h-screen bg-paper text-ink lg:grid-cols-[minmax(0,1.1fr)_minmax(0,1fr)]">
                <section className="hidden flex-col justify-between bg-pine-deep p-12 text-paper lg:flex xl:p-16">
                    <p className="text-xs font-semibold tracking-[0.16em] text-paper/50 uppercase">Kasir dan stok</p>
                    <div>
                        <p className="max-w-lg font-serif text-6xl leading-[1.05] xl:text-7xl">{name}</p>
                        {store.address && (
                            <p className="mt-8 max-w-sm whitespace-pre-line text-paper/70">{store.address}</p>
                        )}
                        {store.phone && <p className="mt-2 text-paper/70">Telp/WA {store.phone}</p>}
                    </div>
                    <p className="text-sm text-paper/50">Jam buka 08.00–22.00 WIB</p>
                </section>

                <main className="flex items-center px-6 py-12">
                    <div className="mx-auto w-full max-w-sm">
                        <OfflineStatus />
                        <p className="font-serif text-2xl lg:hidden">{name}</p>
                        <h1 className="mt-8 font-serif text-4xl leading-tight lg:mt-0">Masuk</h1>
                        <p className="mt-2 text-ink/60">Pakai username dan password dari pemilik toko.</p>
                        {status && (
                            <Notice tone="good" className="mt-6">
                                {status}
                            </Notice>
                        )}

                        <Form
                            action="/login"
                            method="post"
                            resetOnError={['password']}
                            invalidateCacheTags={CASHIER_SCREEN}
                            className="mt-8 flex flex-col gap-5"
                        >
                            {({ errors, processing }) => (
                                <>
                                    <Field
                                        label="Username"
                                        name="username"
                                        error={errors.username}
                                        autoComplete="username"
                                        autoCapitalize="none"
                                        autoFocus
                                        required
                                    />
                                    <Field
                                        label="Password"
                                        name="password"
                                        type="password"
                                        error={errors.password}
                                        autoComplete="current-password"
                                        required
                                    />

                                    <SubmitButton processing={processing} busyLabel="Memeriksa...">
                                        Masuk
                                    </SubmitButton>
                                </>
                            )}
                        </Form>

                        <p className="mt-10 text-sm text-ink/60">Belum punya akun? Minta pemilik toko membuatkannya.</p>
                    </div>
                </main>
            </div>
        </>
    );
}
