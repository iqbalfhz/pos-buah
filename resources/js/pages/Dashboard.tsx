import { Head, Link } from '@inertiajs/react';

type Role = 'pemilik' | 'karyawan';

const ROLE_LABELS: Record<Role, string> = {
    pemilik: 'Pemilik',
    karyawan: 'Karyawan',
};

interface Props {
    name: string;
    userName: string;
    role: Role;
}

export default function Dashboard({ name, userName, role }: Props) {
    return (
        <>
            <Head title="Beranda" />

            <div className="min-h-screen bg-paper text-ink">
                <header className="flex items-center justify-between border-b border-ink/10 px-6 py-4">
                    <span className="font-serif text-xl">{name}</span>
                    <Link
                        href="/logout"
                        method="post"
                        as="button"
                        className="rounded-full px-4 py-2 text-sm font-medium text-ink/70 transition-colors hover:bg-ink/[0.06] hover:text-ink"
                    >
                        Keluar
                    </Link>
                </header>

                <main className="mx-auto max-w-3xl px-6 py-12">
                    <h1 className="font-serif text-4xl">Halo, {userName}</h1>
                    <p className="mt-3 flex items-center gap-2 text-ink/70">
                        Anda masuk sebagai
                        <span className="rounded-full bg-pine/10 px-3 py-0.5 text-sm font-medium text-pine">
                            {ROLE_LABELS[role]}
                        </span>
                    </p>
                </main>
            </div>
        </>
    );
}
