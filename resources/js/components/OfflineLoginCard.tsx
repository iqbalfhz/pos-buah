import { Form, Link } from '@inertiajs/react';
import { useState } from 'react';

import PinField from '@/components/PinField';
import SubmitButton from '@/components/SubmitButton';
import { saveOfflineLogin, useOfflineLogins } from '@/lib/offlineCashier';
import { CASHIER_SCREEN } from '@/lib/sales';
import type { User } from '@/types';

interface Props {
    user: User;
    offlinePass: string;
}

/** Asks for the PIN once per PC, so this account can open the cashier screen here without internet. */
export default function OfflineLoginCard({ user, offlinePass }: Props) {
    const logins = useOfflineLogins();
    const [pin, setPin] = useState('');
    const [saveError, setSaveError] = useState<string>();

    const isEnabled = logins?.some((login) => login.user_id === user.id && login.pin_set_at === user.pin_set_at);
    if (logins === null || isEnabled) {
        return null;
    }

    if (user.pin_set_at === null) {
        return (
            <p className="mb-8 text-sm text-ink/60">
                Akun ini belum punya PIN, jadi kasir belum bisa dibuka saat internet putus. Buat PIN di halaman{' '}
                <Link href="/profile/edit" className="text-pine underline underline-offset-2">
                    Profil
                </Link>
                .
            </p>
        );
    }

    async function keepOnThisPc() {
        try {
            await saveOfflineLogin(user, pin, offlinePass);
        } catch {
            setSaveError('PIN benar, tapi penyimpanan di PC ini bermasalah. Coba lagi.');
        }
    }

    return (
        <section className="mb-10 border-l-2 border-pine pl-4">
            <h2 className="font-medium">Aktifkan login offline di PC ini</h2>
            <p className="mt-1 text-sm text-ink/70">
                Ketik PIN sekali saja, supaya kasir tetap bisa dibuka saat internet putus.
            </p>
            <Form
                action="/offline-logins"
                method="post"
                options={{ preserveScroll: true }}
                invalidateCacheTags={CASHIER_SCREEN}
                onSuccess={() => void keepOnThisPc()}
                className="mt-3 flex flex-wrap items-end gap-3"
            >
                {({ errors, processing }) => (
                    <>
                        <PinField
                            label={`PIN ${user.name}`}
                            value={pin}
                            onChange={(event) => setPin(event.target.value)}
                            required
                        />
                        <SubmitButton processing={processing} busyLabel="Memeriksa...">
                            Aktifkan
                        </SubmitButton>
                        <p role="alert" className="w-full text-sm text-brick empty:hidden">
                            {errors.pin ?? saveError}
                        </p>
                    </>
                )}
            </Form>
        </section>
    );
}
