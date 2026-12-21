import { type FormEvent, useState } from 'react';

import PinField from '@/components/PinField';
import RadioPills from '@/components/RadioPills';
import SubmitButton from '@/components/SubmitButton';
import { unlockWithPin } from '@/lib/pinLock';
import type { OfflineLogin, OpenLogin } from '@/types';

interface Props {
    logins: OfflineLogin[];
    onOpen: (login: OpenLogin) => void;
}

/** Logs in with a PIN on the screen that opens without internet. */
export default function PinLogin({ logins, onOpen }: Props) {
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

        onOpen({ user_id: login.user_id, name: login.name, role: login.role, offline_pass: offlinePass });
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
