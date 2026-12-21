import { Form } from '@inertiajs/react';

import { CountedCashField } from '@/components/ShiftFields';
import SubmitButton from '@/components/SubmitButton';
import AppLayout from '@/layouts/AppLayout';
import { formatStoreTime, SHIFT_LABELS } from '@/lib/shifts';
import type { Shift } from '@/types';

interface Props {
    shift: Shift;
}

export default function ShiftsEdit({ shift }: Props) {
    return (
        <AppLayout title="Tutup shift">
            <h1 className="font-serif text-4xl">Tutup {SHIFT_LABELS[shift.kind]}</h1>
            <p className="mt-3 max-w-xl text-ink/70">
                Dibuka {formatStoreTime(shift.opened_at)}. Hitung semua uang tunai di laci, termasuk uang awal, lalu
                tulis jumlahnya. Selisihnya tampil setelah shift ditutup.
            </p>

            <Form action={`/shifts/${shift.id}`} method="put" className="mt-8 flex max-w-md flex-col gap-5">
                {({ errors, processing }) => (
                    <>
                        <CountedCashField error={errors.counted_cash} />
                        <SubmitButton processing={processing}>Tutup shift</SubmitButton>
                    </>
                )}
            </Form>
        </AppLayout>
    );
}
