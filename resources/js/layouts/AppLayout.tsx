import { Head, Link, usePage } from '@inertiajs/react';
import { type ReactNode, useEffect } from 'react';

import OfflineStatus from '@/components/OfflineStatus';
import ShiftReminder from '@/components/ShiftReminder';
import { followOnline } from '@/lib/offlineCashier';
import { SHIFT_LABELS } from '@/lib/shifts';
import type { SharedProps } from '@/types';

interface Props {
    title: string;
    /** Gives the page the full width, for the cashier screen. */
    wide?: boolean;
    children: ReactNode;
}

export default function AppLayout({ title, wide = false, children }: Props) {
    const { props, url } = usePage<SharedProps>();
    const { name, status, user, shift } = props;
    const isCashierScreen = url.startsWith('/sales/create');
    const isPayroll = url.includes('/payrolls');

    useEffect(() => {
        if (user) {
            void followOnline(user, shift);
        }
    }, [user, shift]);

    return (
        <>
            <Head title={title} />

            <div className="min-h-screen bg-paper text-ink print:bg-white">
                <header className="flex flex-wrap items-center gap-x-6 gap-y-2 border-b border-ink/10 px-6 py-4 print:hidden">
                    <span className="font-serif text-xl">{name}</span>

                    <nav className="flex flex-wrap gap-1 text-sm">
                        <NavLink href="/" isCurrent={url === '/'}>
                            Beranda
                        </NavLink>
                        <NavLink href="/sales/create" isCurrent={isCashierScreen}>
                            Kasir
                        </NavLink>
                        <NavLink href="/sales" isCurrent={url.startsWith('/sales') && !isCashierScreen}>
                            Riwayat
                        </NavLink>
                        <NavLink href="/reports" isCurrent={url.startsWith('/reports')}>
                            Laporan
                        </NavLink>
                        <NavLink href="/stock-entries/create" isCurrent={url.startsWith('/stock-entries')}>
                            Stok masuk
                        </NavLink>
                        <NavLink href="/stock-losses/create" isCurrent={url.startsWith('/stock-losses')}>
                            Buah terbuang
                        </NavLink>
                        {user?.role === 'pemilik' && (
                            <>
                                <NavLink href="/packings/create" isCurrent={url.startsWith('/packings')}>
                                    Packing
                                </NavLink>
                                <NavLink href="/products" isCurrent={url.startsWith('/products')}>
                                    Produk
                                </NavLink>
                                <NavLink href="/prices/edit" isCurrent={url.startsWith('/prices')}>
                                    Harga
                                </NavLink>
                                <NavLink href="/users" isCurrent={url.startsWith('/users') && !isPayroll}>
                                    Karyawan
                                </NavLink>
                                <NavLink href="/payrolls" isCurrent={isPayroll}>
                                    Gaji
                                </NavLink>
                                <NavLink href="/settings/edit" isCurrent={url.startsWith('/settings')}>
                                    Pengaturan
                                </NavLink>
                            </>
                        )}
                    </nav>

                    <div className="ml-auto flex items-center gap-3 text-sm">
                        {shift && (
                            <>
                                <span className="rounded-full bg-pine/10 px-3 py-1 font-medium text-pine">
                                    {SHIFT_LABELS[shift.kind]}
                                </span>
                                <Link
                                    href={`/shifts/${shift.id}/edit`}
                                    className="font-medium text-pine hover:underline"
                                >
                                    Tutup shift
                                </Link>
                            </>
                        )}
                        <Link
                            href="/logout"
                            method="post"
                            as="button"
                            className="rounded-full px-4 py-2 font-medium text-ink/70 transition-colors hover:bg-ink/[0.06] hover:text-ink"
                        >
                            Keluar
                        </Link>
                    </div>
                </header>

                <main className={`mx-auto px-6 py-10 print:p-0 ${wide ? 'max-w-6xl' : 'max-w-4xl'}`}>
                    <div className="print:hidden">
                        <OfflineStatus />
                        {shift && <ShiftReminder shift={shift} />}
                        {status && <p className="mb-6 rounded-md bg-pine/10 px-4 py-3 text-sm text-pine">{status}</p>}
                    </div>
                    {children}
                </main>
            </div>
        </>
    );
}

interface NavLinkProps {
    href: string;
    isCurrent: boolean;
    children: ReactNode;
}

function NavLink({ href, isCurrent, children }: NavLinkProps) {
    const colors = isCurrent ? 'bg-ink text-paper' : 'text-ink/70 hover:bg-ink/[0.06] hover:text-ink';

    return (
        <Link href={href} className={`rounded-full px-2.5 py-1.5 transition-colors ${colors}`}>
            {children}
        </Link>
    );
}
