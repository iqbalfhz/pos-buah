import { http, router, usePage } from '@inertiajs/react';
import { useEffect, useState } from 'react';

import { useOfflineLogins, useOnlineUser } from '@/lib/offlineCashier';
import { sendOfflineWork } from '@/lib/offlineQueue';
import { useOfflineSales } from '@/lib/offlineSales';
import { useOfflineShifts } from '@/lib/offlineShifts';
import { SHIFT_LABELS } from '@/lib/shifts';
import type { OfflineSale, OfflineShift } from '@/types';

const RETRY_INTERVAL_MS = 15_000;
const CHECK_TIMEOUT_MS = 10_000;
const HEALTH_CHECK = '/up';
const NETWORK_ERROR = 'ERR_NETWORK';

interface Props {
    /** Who logged in with a PIN on the offline screen. */
    cashierId?: number;
}

/** Tells the cashier when the connection is down, and sends the work kept in this browser once it's back. */
export default function OfflineStatus({ cashierId }: Props) {
    // The offline screen shows up because the server didn't answer, so it starts from there.
    const isOfflineScreen = usePage().component === 'OfflineSales/Create';
    const [isOffline, setIsOffline] = useIsOffline(isOfflineScreen);
    const [isSignedOut, setIsSignedOut] = useState(false);
    const sales = useOfflineSales();
    const shifts = useOfflineShifts();
    const keptCount = sales.length + shifts.length;
    const waiting = describeWaiting(sales, shifts);

    useEffect(() => {
        if (keptCount === 0) {
            return;
        }

        async function send() {
            const result = await sendOfflineWork();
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
    }, [keptCount, isOfflineScreen, setIsOffline]);

    if (!isOffline && !isOfflineScreen && keptCount === 0) {
        return null;
    }

    const colors = isOffline || keptCount > 0 ? 'bg-brick/10 text-brick' : 'bg-pine/10 text-pine';

    return (
        <div role="status" className={`mb-6 flex flex-col gap-1 rounded-md px-4 py-3 text-sm ${colors}`}>
            <Connection isOffline={isOffline} isOfflineScreen={isOfflineScreen} cashierId={cashierId} />
            {waiting !== '' && (
                <p>
                    {waiting} tersimpan di PC ini dan belum terkirim ke server.{' '}
                    {isSignedOut && (
                        <a href="/sales/create" className="font-medium underline">
                            Login lagi untuk mengirim
                        </a>
                    )}
                </p>
            )}
            {shifts.filter(isRejected).map((shift) => (
                <p key={shift.uuid}>
                    {SHIFT_LABELS[shift.kind]} ditolak server: {shift.rejection} Beri tahu pemilik.
                </p>
            ))}
            {sales.filter(isRejected).map((sale) => (
                <p key={sale.uuid}>
                    Transaksi {sale.number} ditolak server: {sale.rejection} Simpan struknya dan beri tahu pemilik.
                </p>
            ))}
        </div>
    );
}

function isRejected(kept: { rejection: string | null }): boolean {
    return kept.rejection !== null;
}

/** Like "2 transaksi dan 1 catatan shift", or empty when nothing waits. */
function describeWaiting(sales: OfflineSale[], shifts: OfflineShift[]): string {
    const counts = [
        { count: sales.filter((sale) => !isRejected(sale)).length, unit: 'transaksi' },
        { count: shifts.filter((shift) => !isRejected(shift)).length, unit: 'catatan shift' },
    ];

    return counts
        .filter(({ count }) => count > 0)
        .map(({ count, unit }) => `${count} ${unit}`)
        .join(' dan ');
}

interface ConnectionProps extends Props {
    isOffline: boolean;
    isOfflineScreen: boolean;
}

function Connection({ isOffline, isOfflineScreen, cashierId }: ConnectionProps) {
    const isCashierScreen = usePage().url.startsWith('/sales/create');
    const canLogInOffline = (useOfflineLogins() ?? []).length > 0;

    if (isOfflineScreen) {
        return isOffline ? (
            <p>Internet putus. Transaksi disimpan di PC ini, lalu dikirim saat internet kembali.</p>
        ) : (
            <p>
                Internet sudah kembali. <OnlineCashierLink cashierId={cashierId} />
            </p>
        );
    }

    if (!isOffline) {
        return null;
    }

    return (
        <p>
            {isCashierScreen
                ? 'Internet putus. Layar ini tetap bisa dipakai, transaksinya disimpan di PC ini. '
                : 'Internet putus. Halaman ini menunggu internet. '}
            {canLogInOffline && (
                <a href="/offline-sales/create" className="font-medium underline">
                    {isCashierScreen ? 'Tutup atau ganti shift dengan PIN' : 'Buka kasir dengan PIN'}
                </a>
            )}
        </p>
    );
}

function OnlineCashierLink({ cashierId }: Props) {
    const onlineUser = useOnlineUser();

    // After a hand-over the browser is still logged in as the previous cashier.
    if (cashierId !== undefined && onlineUser !== null && cashierId !== onlineUser) {
        return (
            <button type="button" onClick={() => router.post('/logout')} className="font-medium underline">
                Login ke Kasir online
            </button>
        );
    }

    return (
        <a href="/sales/create" className="font-medium underline">
            Pindah ke Kasir online
        </a>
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
