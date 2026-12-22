import { Head, Link, usePage } from '@inertiajs/react';

import { buttonClass } from '@/lib/buttons';
import type { SharedProps } from '@/types';

/** The server's own messages are in English. */
const MESSAGES: Record<number, string> = {
    403: 'Akun Anda tidak boleh membuka halaman ini.',
    404: 'Halaman ini tidak ada. Mungkin alamatnya salah ketik, atau datanya sudah tidak ada.',
    419: 'Halaman ini sudah terlalu lama terbuka. Muat ulang, lalu coba lagi.',
    429: 'Terlalu banyak permintaan. Tunggu sebentar, lalu coba lagi.',
    500: 'Ada masalah di server. Coba lagi sebentar lagi.',
    503: 'Aplikasi sedang dirawat. Coba lagi sebentar lagi.',
};

interface Props {
    error: {
        status: number;
        message: string;
    };
}

export default function Error({ error }: Props) {
    // Shared props are missing when they fail to load, which may be the error itself.
    const { name } = usePage<Partial<SharedProps>>().props;

    return (
        <>
            <Head title={`Error ${error.status}`} />

            <div className="flex min-h-screen flex-col bg-paper px-6 py-10 text-ink">
                {name && <p className="font-serif text-xl">{name}</p>}
                <main className="mx-auto flex w-full max-w-lg flex-1 flex-col justify-center py-16">
                    <p className="font-serif text-8xl leading-none text-pine">{error.status}</p>
                    <h1 className="mt-6 font-serif text-3xl leading-tight">
                        {MESSAGES[error.status] ?? error.message}
                    </h1>
                    <div className="mt-8">
                        <Link href="/" className={buttonClass('primary', true)}>
                            Kembali ke Beranda
                        </Link>
                    </div>
                </main>
            </div>
        </>
    );
}
