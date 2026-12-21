import { Head, usePage } from '@inertiajs/react';
import { useEffect, useState } from 'react';

import Cashier from '@/components/Cashier';
import { CloseShiftForm, OpenShiftForm } from '@/components/OfflineShiftForms';
import OfflineStatus from '@/components/OfflineStatus';
import PinLogin from '@/components/PinLogin';
import ShiftEndNotice from '@/components/ShiftEndNotice';
import { useKnownScreen, useKnownShift, useOfflineLogins } from '@/lib/offlineCashier';
import { hasShiftEnded, SHIFT_LABELS, useNow } from '@/lib/shifts';
import type { OpenLogin, SharedProps } from '@/types';

/** Opens without internet: everything here comes from this browser, not from the server. */
export default function OfflineSalesCreate() {
    const { name } = usePage<SharedProps>().props;
    const logins = useOfflineLogins();
    const screen = useKnownScreen();
    const knownShift = useKnownShift();
    const now = useNow();
    const [login, setLogin] = useState<OpenLogin | null>(null);
    const [isClosing, setIsClosing] = useState(false);
    const [notice, setNotice] = useState<string>();
    const hasEnded = knownShift !== null && hasShiftEnded(knownShift, now);
    const shift = knownShift?.user_id === login?.user_id && !hasEnded ? knownShift : null;

    // Shift 1 ends with a logout at 15.00, just like online.
    useEffect(() => {
        if (hasEnded) {
            setLogin(null);
            setIsClosing(false);
            setNotice('Shift 1 selesai jam 15.00. Kalau lembur, login lagi dan pilih Shift 2.');
        }
    }, [hasEnded]);

    function logIn(opened: OpenLogin) {
        setLogin(opened);
        setNotice(undefined);
    }

    function logOut(reason?: string) {
        setLogin(null);
        setIsClosing(false);
        setNotice(reason);
    }

    return (
        <>
            <Head title="Kasir offline" />

            <div className="min-h-screen bg-paper text-ink print:bg-white">
                <header className="flex flex-wrap items-center gap-x-4 gap-y-2 border-b border-ink/10 px-6 py-4 text-sm print:hidden">
                    <span className="font-serif text-xl">{name}</span>
                    {login && (
                        <>
                            <span className="ml-auto text-ink/70">{login.name}</span>
                            {shift && (
                                <>
                                    <span className="rounded-full bg-pine/10 px-3 py-1 font-medium text-pine">
                                        {SHIFT_LABELS[shift.kind]}
                                    </span>
                                    <button
                                        type="button"
                                        onClick={() => setIsClosing(true)}
                                        className="font-medium text-pine hover:underline"
                                    >
                                        Tutup shift
                                    </button>
                                </>
                            )}
                            <button
                                type="button"
                                onClick={() => logOut()}
                                className="rounded-full px-4 py-2 font-medium text-ink/70 transition-colors hover:bg-ink/[0.06] hover:text-ink"
                            >
                                Keluar
                            </button>
                        </>
                    )}
                </header>

                <main className="mx-auto max-w-6xl px-6 py-10 print:p-0">
                    <div className="print:hidden">
                        <OfflineStatus cashierId={login?.user_id} />
                        {shift && !isClosing && (
                            <ShiftEndNotice shift={shift} now={now}>
                                <button
                                    type="button"
                                    onClick={() => setIsClosing(true)}
                                    className="font-medium underline"
                                >
                                    Hitung laci dan tutup shift sekarang
                                </button>
                            </ShiftEndNotice>
                        )}
                        {notice && <p className="mb-6 rounded-md bg-pine/10 px-4 py-3 text-sm text-pine">{notice}</p>}
                    </div>

                    {login === null && logins !== null && <PinLogin logins={logins} onOpen={logIn} />}
                    {login && !shift && <OpenShiftForm cashier={login} now={now} />}
                    {login && shift && isClosing && (
                        <CloseShiftForm
                            cashier={login}
                            shift={shift}
                            onClosed={() =>
                                logOut(
                                    `${SHIFT_LABELS[shift.kind]} ditutup. Selisih laci tampil di Laporan setelah internet kembali.`,
                                )
                            }
                            onCancel={() => setIsClosing(false)}
                        />
                    )}
                    {login && shift && !isClosing && screen && (
                        <Cashier
                            screen={screen}
                            cashier={{ name: login.name, offline_pass: login.offline_pass, shift }}
                            isAlwaysOffline
                        />
                    )}
                </main>
            </div>
        </>
    );
}
