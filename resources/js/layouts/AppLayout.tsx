import { Head, Link, usePage } from '@inertiajs/react';
import { Menu } from 'lucide-react';
import { type ReactNode, useEffect, useState } from 'react';

import Notice from '@/components/Notice';
import OfflineStatus from '@/components/OfflineStatus';
import ShiftReminder from '@/components/ShiftReminder';
import Sidebar from '@/components/Sidebar';
import { followOnline } from '@/lib/offlineCashier';
import { formatStoreClock, formatStoreDate, SHIFT_LABELS, useNow } from '@/lib/shifts';
import type { CurrentShift, SharedProps, User } from '@/types';

interface Props {
    title: string;
    /** Gives the page the full width, for the cashier screen and the dashboard. */
    wide?: boolean;
    children: ReactNode;
}

export default function AppLayout({ title, wide = false, children }: Props) {
    const { name, status, user, shift } = usePage<SharedProps>().props;
    const [isMenuOpen, setIsMenuOpen] = useState(false);

    useEffect(() => {
        if (user) {
            void followOnline(user, shift);
        }
    }, [user, shift]);

    useEffect(() => {
        const closeOnEscape = (event: KeyboardEvent) => event.key === 'Escape' && setIsMenuOpen(false);
        window.addEventListener('keydown', closeOnEscape);

        return () => window.removeEventListener('keydown', closeOnEscape);
    }, []);

    return (
        <>
            <Head title={title} />

            <div className="min-h-screen bg-paper text-ink lg:pl-64 print:bg-white print:pl-0">
                {user && <Sidebar user={user} isOpen={isMenuOpen} onClose={() => setIsMenuOpen(false)} />}

                <header className="sticky top-0 z-20 flex h-16 items-center gap-3 border-b border-ink/10 bg-paper px-4 sm:px-6 lg:px-8 print:hidden">
                    <button
                        type="button"
                        onClick={() => setIsMenuOpen(true)}
                        aria-label="Buka menu"
                        className="-ml-2 rounded-full p-2 text-ink/70 hover:bg-ink/[0.06] hover:text-ink lg:hidden"
                    >
                        <Menu size={22} />
                    </button>
                    <span className="hidden truncate font-serif text-xl sm:block lg:hidden">{name}</span>
                    <Today />

                    <div className="ml-auto flex items-center gap-2 text-sm">
                        {user && <ShiftStatus user={user} shift={shift} />}
                    </div>
                </header>

                <main
                    className={`mx-auto w-full px-4 py-8 sm:px-6 lg:px-8 lg:py-10 print:p-0 ${wide ? 'max-w-7xl' : 'max-w-4xl'}`}
                >
                    <div className="print:hidden">
                        <OfflineStatus />
                        {shift && <ShiftReminder shift={shift} />}
                        {status && (
                            <Notice tone="good" className="mb-6">
                                {status}
                            </Notice>
                        )}
                    </div>
                    {children}
                </main>
            </div>
        </>
    );
}

function Today() {
    const now = useNow();

    return <p className="hidden text-sm text-ink/60 lg:block">{formatStoreDate(now)}</p>;
}

function ShiftStatus({ user, shift }: { user: User; shift: CurrentShift | null }) {
    if (!shift) {
        return (
            user.role === 'pemilik' && (
                <Link
                    href="/shifts/create"
                    className="rounded-full px-4 py-2 font-medium text-pine transition-colors hover:bg-pine/10"
                >
                    Buka shift
                </Link>
            )
        );
    }

    return (
        <>
            <span className="flex items-center gap-2 rounded-full bg-pine/10 px-3 py-1.5 font-medium whitespace-nowrap text-pine">
                <span className="size-2 rounded-full bg-pine" aria-hidden />
                {SHIFT_LABELS[shift.kind]}
                <span className="hidden font-normal text-pine/70 sm:inline">
                    sejak {formatStoreClock(shift.opened_at)}
                </span>
            </span>
            <Link
                href={`/shifts/${shift.id}/edit`}
                className="rounded-full px-4 py-2 font-medium whitespace-nowrap text-ink/70 transition-colors hover:bg-ink/[0.06] hover:text-ink"
            >
                Tutup shift
            </Link>
        </>
    );
}
