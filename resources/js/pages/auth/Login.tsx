import { Form, Head } from '@inertiajs/react';
import type { InputHTMLAttributes } from 'react';

interface Props {
    name: string;
}

export default function Login({ name }: Props) {
    return (
        <>
            <Head title="Masuk" />

            <main className="flex min-h-screen items-center bg-paper px-6 text-ink">
                <div className="mx-auto w-full max-w-sm">
                    <p className="text-sm tracking-wide text-ink/60 uppercase">Kasir</p>
                    <h1 className="mt-1 font-serif text-4xl leading-tight">{name}</h1>

                    <Form
                        action="/login"
                        method="post"
                        resetOnError={['password']}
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

                                <button
                                    type="submit"
                                    disabled={processing}
                                    className="mt-2 rounded-full bg-pine px-6 py-3 font-medium text-paper transition-colors hover:bg-pine/90 disabled:opacity-60"
                                >
                                    {processing ? 'Memeriksa...' : 'Masuk'}
                                </button>
                            </>
                        )}
                    </Form>

                    <p className="mt-10 text-sm text-ink/60">Belum punya akun? Minta pemilik toko membuatkannya.</p>
                </div>
            </main>
        </>
    );
}

interface FieldProps extends InputHTMLAttributes<HTMLInputElement> {
    label: string;
    name: string;
    error?: string;
}

function Field({ label, name, error, ...input }: FieldProps) {
    return (
        <label className="flex flex-col gap-1.5">
            <span className="text-sm font-medium">{label}</span>
            <input
                name={name}
                aria-invalid={error ? true : undefined}
                className="rounded-md bg-ink/[0.06] px-4 py-3 outline-none focus:bg-ink/[0.09] focus:ring-2 focus:ring-pine/40"
                {...input}
            />
            {error && <span className="text-sm text-brick">{error}</span>}
        </label>
    );
}
