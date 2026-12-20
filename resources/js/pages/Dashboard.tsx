import { Link, usePage } from '@inertiajs/react';

import AppLayout from '@/layouts/AppLayout';
import type { Role, SharedProps } from '@/types';

const ROLE_LABELS: Record<Role, string> = {
    pemilik: 'Pemilik',
    karyawan: 'Karyawan',
};

export default function Dashboard() {
    const { user, shift } = usePage<SharedProps>().props;

    return (
        <AppLayout title="Beranda">
            {user && (
                <>
                    <h1 className="font-serif text-4xl">Halo, {user.name}</h1>
                    <p className="mt-3 flex items-center gap-2 text-ink/70">
                        Anda masuk sebagai
                        <span className="rounded-full bg-pine/10 px-3 py-0.5 text-sm font-medium text-pine">
                            {ROLE_LABELS[user.role]}
                        </span>
                    </p>

                    {user.role === 'pemilik' && !shift && (
                        <p className="mt-8 text-ink/70">
                            Mau jaga kasir sendiri?{' '}
                            <Link href="/shifts/create" className="font-medium text-pine hover:underline">
                                Buka shift
                            </Link>
                        </p>
                    )}
                </>
            )}
        </AppLayout>
    );
}
