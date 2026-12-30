import { type FormEvent, useState } from 'react';

import PageHeader from '@/components/PageHeader';
import { CashCountFields, OpeningFields } from '@/components/ShiftFields';
import SubmitButton from '@/components/SubmitButton';
import { closeShift, openShift, shiftKindsAt } from '@/lib/offlineShifts';
import { cashCount, formatStoreTime, SHIFT_LABELS } from '@/lib/shifts';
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
            <PageHeader
                title="Buka shift"
                description='Hitung uang di laci sebelum mulai berjualan. Kalau shift sebelumnya belum ditutup, shift itu ditandai "belum dihitung".'
            />
            <form onSubmit={(event) => void open(event)} className="flex flex-col gap-5">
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
    const [typed, setTyped] = useState<Record<number, string>>({});
    const [error, setError] = useState<string>();
    const [isSaving, setIsSaving] = useState(false);

    async function close(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();

        setIsSaving(true);
        try {
            await closeShift(cashier, shift, cashCount(typed));
            onClosed();
        } catch {
            setError(STORAGE_PROBLEM);
            setIsSaving(false);
        }
    }

    return (
        <section className="max-w-md">
            <PageHeader
                title={`Tutup ${SHIFT_LABELS[shift.kind]}`}
                description={`Dibuka ${formatStoreTime(shift.opened_at)}. Hitung semua uang tunai di laci per pecahan. Selisihnya tampil di Laporan setelah internet kembali.`}
            />
            <form onSubmit={(event) => void close(event)} className="flex flex-col gap-5">
                <CashCountFields typed={typed} onChange={setTyped} errors={{ cash_count: error }} />
                <SubmitButton processing={isSaving}>Tutup shift</SubmitButton>
                <button type="button" onClick={onCancel} className="text-sm font-medium text-pine hover:underline">
                    Kembali ke kasir
                </button>
            </form>
        </section>
    );
}
