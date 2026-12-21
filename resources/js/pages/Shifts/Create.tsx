import { Form } from '@inertiajs/react';
import { useState } from 'react';

import Field from '@/components/Field';
import RadioPills from '@/components/RadioPills';
import SubmitButton from '@/components/SubmitButton';
import AppLayout from '@/layouts/AppLayout';
import { CASHIER_SCREEN } from '@/lib/sales';
import { SHIFT_LABELS } from '@/lib/shifts';
import type { ShiftKind } from '@/types';

interface Props {
    kinds: ShiftKind[];
}

export default function ShiftsCreate({ kinds }: Props) {
    const [kind, setKind] = useState<ShiftKind | ''>(kinds.length === 1 ? kinds[0] : '');
    const options = kinds.map((value) => ({ value, label: SHIFT_LABELS[value] }));

    return (
        <AppLayout title="Buka shift">
            <h1 className="font-serif text-4xl">Buka shift</h1>
            <p className="mt-3 max-w-xl text-ink/70">
                Hitung uang di laci sebelum mulai berjualan. Sebelum jam 15.00 hanya ada Shift 1, mulai jam 15.00 hanya
                Shift 2.
            </p>

            <Form
                action="/shifts"
                method="post"
                invalidateCacheTags={CASHIER_SCREEN}
                className="mt-8 flex max-w-md flex-col gap-5"
            >
                {({ errors, processing }) => (
                    <>
                        <RadioPills
                            legend="Shift"
                            name="kind"
                            options={options}
                            value={kind}
                            onChange={setKind}
                            error={errors.kind}
                        />
                        <Field
                            label="Uang awal di laci (Rp)"
                            name="opening_cash"
                            type="number"
                            inputMode="numeric"
                            min={0}
                            error={errors.opening_cash}
                            autoFocus
                            required
                        />

                        <SubmitButton processing={processing}>Buka shift</SubmitButton>
                    </>
                )}
            </Form>
        </AppLayout>
    );
}
