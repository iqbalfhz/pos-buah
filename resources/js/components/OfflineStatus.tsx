import { http, router, usePage } from '@inertiajs/react';
import { useEffect, useState } from 'react';

import { useOfflineLogins } from '@/lib/offlineCashier';
import { sendOfflineSales, useOfflineSales } from '@/lib/offlineSales';

const RETRY_INTERVAL_MS = 15_000;
const CHECK_TIMEOUT_MS = 10_000;
const HEALTH_CHECK = '/up';
const NETWORK_ERROR = 'ERR_NETWORK';

/** Tells the cashier when the connection is down, and sends the sales kept in this browser once it's back. */
export default function OfflineStatus() {
    // The offline screen shows up because the server didn't answer, so it starts from there.
    const isOfflineScreen = usePage().component === 'OfflineSales/Create';
    const [isOffline, setIsOffline] = useIsOffline(isOfflineScreen);
    const [isSignedOut, setIsSignedOut] = useState(false);
    const sales = useOfflineSales();
    const waiting = sales.filter((sale) => sale.rejection === null).length;
    const rejected = sales.filter((sale) => sale.rejection !== null);

    useEffect(() => {
        if (sales.length === 0) {
            return;
        }

        async function send() {
            const result = await sendOfflineSales();
            if (result === null) {
                return;
            }

            setIsOffline(result.problem === 'unreachable');
            setIsSignedOut(result.problem === 'signed_out');
            if (result.sent > 0 && !isOfflineScreen) {
                router.reload();
            }
        }

        const sendNow = () => void send();
        const timer = setInterval(sendNow, RETRY_INTERVAL_MS);

        sendNow();
        window.addEventListener('online', sendNow);

        return () => {
            clearInterval(timer);
            window.removeEventListener('online', sendNow);
        };
    }, [sales.length, isOfflineScreen, setIsOffline]);

    if (!isOffline && !isOfflineScreen && sales.length === 0) {
        return null;
    }

    const colors = isOffline || sales.length > 0 ? 'bg-brick/10 text-brick' : 'bg-pine/10 text-pine';

    return (
        <div role="status" className={`mb-6 flex flex-col gap-1 rounded-md px-4 py-3 text-sm ${colors}`}>
            <Connection isOffline={isOffline} isOfflineScreen={isOfflineScreen} />
            {waiting > 0 && (
                <p>
                    {waiting} transaksi tersimpan di PC ini dan belum terkirim ke server.{' '}
                    {isSignedOut && (
                        <a href="/sales/create" className="font-medium underline">
                            Login lagi untuk mengirim
                        </a>
                    )}
                </p>
            )}
            {rejected.map((sale) => (
                <p key={sale.uuid}>
                    Transaksi {sale.number} ditolak server: {sale.rejection} Simpan struknya dan beri tahu pemilik.
                </p>
            ))}
        </div>
    );
}

function Connection({ isOffline, isOfflineScreen }: { isOffline: boolean; isOfflineScreen: boolean }) {
    const isCashierScreen = usePage().url.startsWith('/sales/create');
    const canLogInOffline = (useOfflineLogins() ?? []).length > 0;

    if (isOfflineScreen) {
        return isOffline ? (
            <p>Internet putus. Transaksi disimpan di PC ini, lalu dikirim saat internet kembali.</p>
        ) : (
            <p>
                Internet sudah kembali.{' '}
                <a href="/sales/create" className="font-medium underline">
                    Pindah ke Kasir online
                </a>
            </p>
        );
    }

    if (!isOffline) {
        return null;
    }

    if (isCashierScreen) {
        return <p>Internet putus. Layar ini tetap bisa dipakai, transaksinya disimpan di PC ini.</p>;
    }

    return (
        <p>
            Internet putus. Halaman ini menunggu internet.{' '}
            {canLogInOffline && (
                <a href="/offline-sales/create" className="font-medium underline">
                    Buka kasir dengan PIN
                </a>
            )}
        </p>
    );
}

/** `navigator.onLine` misses a router that's on without internet, so failed requests count too. */
function useIsOffline(startsOffline: boolean) {
    const [isOffline, setIsOffline] = useState(startsOffline);

    useEffect(() => {
        const goOffline = () => setIsOffline(true);
        const goOnline = () => setIsOffline(false);
        const stopWatchingErrors = http.onError((error) => {
            if (error.code === NETWORK_ERROR) {
                goOffline();
            }
        });
        const stopWatchingResponses = http.onResponse((response) => {
            goOnline();

            return response;
        });

        if (!navigator.onLine) {
            goOffline();
        }
        window.addEventListener('offline', goOffline);
        window.addEventListener('online', goOnline);

        return () => {
            stopWatchingErrors();
            stopWatchingResponses();
            window.removeEventListener('offline', goOffline);
            window.removeEventListener('online', goOnline);
        };
    }, []);

    // Nothing else notices the connection's return while no request is made.
    useEffect(() => {
        if (!isOffline) {
            return;
        }

        const check = () => void isServerReachable().then((isReachable) => setIsOffline(!isReachable));
        const timer = setInterval(check, RETRY_INTERVAL_MS);

        check();

        return () => clearInterval(timer);
    }, [isOffline]);

    return [isOffline, setIsOffline] as const;
}

async function isServerReachable(): Promise<boolean> {
    try {
        return (await fetch(HEALTH_CHECK, { signal: AbortSignal.timeout(CHECK_TIMEOUT_MS) })).ok;
    } catch {
        return false;
    }
}
