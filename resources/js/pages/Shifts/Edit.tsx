import { Form } from '@inertiajs/react';
import { useState } from 'react';

import PageHeader from '@/components/PageHeader';
import { CashCountFields } from '@/components/ShiftFields';
import SubmitButton from '@/components/SubmitButton';
import AppLayout from '@/layouts/AppLayout';
import { formatRupiah } from '@/lib/products';
import { formatStoreTime, SHIFT_LABELS } from '@/lib/shifts';
import type { Shift } from '@/types';

interface Props {
    closing_shift: Shift;
}

export default function ShiftsEdit({ closing_shift: shift }: Props) {
    const [typed, setTyped] = useState<Record<number, string>>({});

    return (
        <AppLayout title="Tutup shift">
            <PageHeader
                title={`Tutup ${SHIFT_LABELS[shift.kind]}`}
                description="Hitung semua uang tunai di laci per pecahan. Totalnya terhitung sendiri, dan selisihnya tampil setelah shift ditutup."
            />

            <dl className="mb-8 flex max-w-md gap-10 border-y border-ink/10 py-4 text-sm tabular-nums">
                <div>
                    <dt className="text-ink/60">Dibuka</dt>
                    <dd className="mt-0.5 font-medium">{formatStoreTime(shift.opened_at)}</dd>
                </div>
                <div>
                    <dt className="text-ink/60">Uang awal</dt>
                    <dd className="mt-0.5 font-medium">{formatRupiah(shift.opening_cash)}</dd>
                </div>
            </dl>

            <Form action={`/shifts/${shift.id}`} method="put" className="flex max-w-md flex-col gap-5">
                {({ errors, processing }) => (
                    <>
                        <CashCountFields typed={typed} onChange={setTyped} errors={errors} />
                        <SubmitButton processing={processing}>Tutup shift</SubmitButton>
                    </>
                )}
            </Form>
        </AppLayout>
    );
}
