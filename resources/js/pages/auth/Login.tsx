import { Form, Head } from '@inertiajs/react';

import Field from '@/components/Field';
import OfflineStatus from '@/components/OfflineStatus';
import SubmitButton from '@/components/SubmitButton';
import { CASHIER_SCREEN } from '@/lib/sales';

interface Props {
    name: string;
    status: string | null;
}

export default function Login({ name, status }: Props) {
    return (
        <>
            <Head title="Masuk" />

            <main className="flex min-h-screen items-center bg-paper px-6 text-ink">
                <div className="mx-auto w-full max-w-sm">
                    <OfflineStatus />
                    <p className="text-sm tracking-wide text-ink/60 uppercase">Kasir</p>
                    <h1 className="mt-1 font-serif text-4xl leading-tight">{name}</h1>
                    {status && <p className="mt-6 rounded-md bg-pine/10 px-4 py-3 text-sm text-pine">{status}</p>}

                    <Form
                        action="/login"
                        method="post"
                        resetOnError={['password']}
                        invalidateCacheTags={CASHIER_SCREEN}
                        className="mt-10 flex flex-col gap-5"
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
        </>
    );
}
