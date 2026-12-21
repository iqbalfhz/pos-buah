import { type FormEvent, useState } from 'react';

import { CountedCashField, OpeningFields } from '@/components/ShiftFields';
import SubmitButton from '@/components/SubmitButton';
import { closeShift, openShift, shiftKindsAt } from '@/lib/offlineShifts';
import { formatStoreTime, SHIFT_LABELS } from '@/lib/shifts';
import type { KnownShift, OpenLogin, ShiftKind } from '@/types';

const STORAGE_PROBLEM = 'Belum tersimpan, karena penyimpanan di PC ini bermasalah. Coba lagi.';

interface OpenShiftFormProps {
    cashier: OpenLogin;
    now: number;
}

/** Opens a shift on this PC. The server hears about it once the connection is back. */
export function OpenShiftForm({ cashier, now }: OpenShiftFormProps) {
    const [error, setError] = useState<string>();
    const [isSaving, setIsSaving] = useState(false);

    async function open(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();

        const data = new FormData(event.currentTarget);
        const kind = data.get('kind') as ShiftKind;
        const openedAt = new Date();
        if (!shiftKindsAt(openedAt, cashier.role).includes(kind)) {
            setError('Shift ini tidak bisa dipilih sekarang. Muat ulang halaman, lalu pilih lagi.');
            return;
        }

        setIsSaving(true);
        try {
            await openShift(cashier, kind, Number(data.get('opening_cash')), openedAt);
        } catch {
            setError(STORAGE_PROBLEM);
            setIsSaving(false);
        }
    }

    return (
        <section className="max-w-md">
            <h1 className="font-serif text-4xl">Buka shift</h1>
            <p className="mt-3 text-ink/70">
                Hitung uang di laci sebelum mulai berjualan. Kalau shift sebelumnya belum ditutup, shift itu ditandai
                "belum dihitung".
            </p>
            <form onSubmit={(event) => void open(event)} className="mt-8 flex flex-col gap-5">
                <OpeningFields kinds={shiftKindsAt(new Date(now), cashier.role)} errors={{ kind: error }} />
                <SubmitButton processing={isSaving}>Buka shift</SubmitButton>
            </form>
        </section>
    );
}

interface CloseShiftFormProps {
    cashier: OpenLogin;
    shift: KnownShift;
    onClosed: () => void;
    onCancel: () => void;
}

/** Closes the shift on this PC. The drawer's difference waits for the server, which knows every sale. */
export function CloseShiftForm({ cashier, shift, onClosed, onCancel }: CloseShiftFormProps) {
    const [error, setError] = useState<string>();
    const [isSaving, setIsSaving] = useState(false);

    async function close(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();

        const countedCash = Number(new FormData(event.currentTarget).get('counted_cash'));
        setIsSaving(true);
        try {
            await closeShift(cashier, shift, countedCash);
            onClosed();
        } catch {
            setError(STORAGE_PROBLEM);
            setIsSaving(false);
        }
    }

    return (
        <section className="max-w-md">
            <h1 className="font-serif text-4xl">Tutup {SHIFT_LABELS[shift.kind]}</h1>
            <p className="mt-3 text-ink/70">
                Dibuka {formatStoreTime(shift.opened_at)}. Hitung semua uang tunai di laci, termasuk uang awal, lalu
                tulis jumlahnya. Selisihnya tampil di Laporan setelah internet kembali.
            </p>
            <form onSubmit={(event) => void close(event)} className="mt-8 flex flex-col gap-5">
                <CountedCashField error={error} />
                <SubmitButton processing={isSaving}>Tutup shift</SubmitButton>
                <button type="button" onClick={onCancel} className="text-sm font-medium text-pine hover:underline">
                    Kembali ke kasir
                </button>
            </form>
        </section>
    );
}
