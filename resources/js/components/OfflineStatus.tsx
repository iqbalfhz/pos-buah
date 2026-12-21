import { http, router } from '@inertiajs/react';
import { useEffect, useState } from 'react';

import { sendOfflineSales, useOfflineSales } from '@/lib/offlineSales';

const SEND_INTERVAL_MS = 15_000;
const NETWORK_ERROR = 'ERR_NETWORK';

/** Tells the cashier when the connection is down, and sends the sales kept in this browser once it's back. */
export default function OfflineStatus() {
    const [isOffline, setIsOffline] = useIsOffline();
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
            if (result.sent > 0) {
                router.reload();
            }
        }

        const sendNow = () => void send();
        const timer = setInterval(sendNow, SEND_INTERVAL_MS);

        sendNow();
        window.addEventListener('online', sendNow);

        return () => {
            clearInterval(timer);
            window.removeEventListener('online', sendNow);
        };
    }, [sales.length, setIsOffline]);

    if (!isOffline && sales.length === 0) {
        return null;
    }

    return (
        <div role="status" className="mb-6 flex flex-col gap-1 rounded-md bg-brick/10 px-4 py-3 text-sm text-brick">
            {isOffline && (
                <p>
                    Internet putus. Layar kasir yang sudah terbuka tetap bisa dipakai, halaman lain menunggu internet.
                </p>
            )}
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

/** `navigator.onLine` misses a router that's on without internet, so failed requests count too. */
function useIsOffline() {
    const [isOffline, setIsOffline] = useState(false);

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

        setIsOffline(!navigator.onLine);
        window.addEventListener('offline', goOffline);
        window.addEventListener('online', goOnline);

        return () => {
            stopWatchingErrors();
            stopWatchingResponses();
            window.removeEventListener('offline', goOffline);
            window.removeEventListener('online', goOnline);
        };
    }, []);

    return [isOffline, setIsOffline] as const;
}
