import { Head, usePage } from '@inertiajs/react';
import { type FormEvent, useState } from 'react';

import Cashier from '@/components/Cashier';
import OfflineStatus from '@/components/OfflineStatus';
import PinField from '@/components/PinField';
import RadioPills from '@/components/RadioPills';
import SubmitButton from '@/components/SubmitButton';
import { useKnownScreen, useKnownShift, useOfflineLogins } from '@/lib/offlineCashier';
import { unlockWithPin } from '@/lib/pinLock';
import { SHIFT_LABELS } from '@/lib/shifts';
import type { OfflineLogin, SharedProps } from '@/types';

type OpenLogin = Pick<OfflineLogin, 'user_id' | 'name'> & { offline_pass: string };

/** Opens without internet: everything here comes from this browser, not from the server. */
export default function OfflineSalesCreate() {
    const { name } = usePage<SharedProps>().props;
    const logins = useOfflineLogins();
    const screen = useKnownScreen();
    const knownShift = useKnownShift();
    const [login, setLogin] = useState<OpenLogin | null>(null);
    const shift = knownShift?.user_id === login?.user_id ? knownShift : null;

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
                                <span className="rounded-full bg-pine/10 px-3 py-1 font-medium text-pine">
                                    {SHIFT_LABELS[shift.kind]}
                                </span>
                            )}
                            <button
                                type="button"
                                onClick={() => setLogin(null)}
                                className="rounded-full px-4 py-2 font-medium text-ink/70 transition-colors hover:bg-ink/[0.06] hover:text-ink"
                            >
                                Keluar
                            </button>
                        </>
                    )}
                </header>

                <main className="mx-auto max-w-6xl px-6 py-10 print:p-0">
                    <div className="print:hidden">
                        <OfflineStatus />
                    </div>

                    {login === null && logins !== null && <PinLogin logins={logins} onOpen={setLogin} />}
                    {login && screen && shift && (
                        <Cashier
                            screen={screen}
                            cashier={{ name: login.name, offline_pass: login.offline_pass, shift }}
                            isAlwaysOffline
                        />
                    )}
                    {login && !shift && <NoShift name={login.name} />}
                </main>
            </div>
        </>
    );
}

interface PinLoginProps {
    logins: OfflineLogin[];
    onOpen: (login: OpenLogin) => void;
}

function PinLogin({ logins, onOpen }: PinLoginProps) {
    const [userId, setUserId] = useState(logins.length === 1 ? String(logins[0].user_id) : '');
    const [pin, setPin] = useState('');
    const [error, setError] = useState<string>();
    const [isChecking, setIsChecking] = useState(false);

    if (logins.length === 0) {
        return (
            <section className="max-w-xl">
                <h1 className="font-serif text-4xl">Kasir offline</h1>
                <p className="mt-3 text-ink/70">
                    Belum ada akun yang bisa login tanpa internet di perangkat ini. Saat internet kembali, login lalu
                    aktifkan PIN di halaman Kasir.
                </p>
            </section>
        );
    }

    async function open(event: FormEvent) {
        event.preventDefault();

        const login = logins.find(({ user_id }) => String(user_id) === userId);
        if (!login) {
            return;
        }

        setIsChecking(true);
        const offlinePass = await unlockWithPin(login.locked_pass, pin);
        setIsChecking(false);

        if (offlinePass === null) {
            setError('PIN salah.');
            setPin('');
            return;
        }

        onOpen({ user_id: login.user_id, name: login.name, offline_pass: offlinePass });
    }

    return (
        <section className="max-w-sm">
            <h1 className="font-serif text-4xl">Kasir offline</h1>
            <p className="mt-3 text-ink/70">Login dengan PIN untuk berjualan tanpa internet.</p>

            <form onSubmit={(event) => void open(event)} className="mt-8 flex flex-col gap-5">
                <RadioPills
                    legend="Nama"
                    name="user_id"
                    options={logins.map((login) => ({ value: String(login.user_id), label: login.name }))}
                    value={userId}
                    onChange={setUserId}
                />
                <PinField
                    label="PIN"
                    value={pin}
                    onChange={(event) => setPin(event.target.value)}
                    error={error}
                    autoFocus
                    required
                />
                <SubmitButton processing={isChecking} busyLabel="Memeriksa...">
                    Masuk
                </SubmitButton>
            </form>
        </section>
    );
}

function NoShift({ name }: { name: string }) {
    return (
        <section className="max-w-xl">
            <h1 className="font-serif text-4xl">Belum ada shift</h1>
            <p className="mt-3 text-ink/70">
                {name} tidak punya shift yang terbuka di PC ini. Sambungkan internet untuk membuka shift.
            </p>
        </section>
    );
}
