import { Form } from '@inertiajs/react';

import { OpeningFields } from '@/components/ShiftFields';
import SubmitButton from '@/components/SubmitButton';
import AppLayout from '@/layouts/AppLayout';
import { CASHIER_SCREEN } from '@/lib/sales';
import type { ShiftKind } from '@/types';

interface Props {
    kinds: ShiftKind[];
}

export default function ShiftsCreate({ kinds }: Props) {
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
                        <OpeningFields kinds={kinds} errors={errors} />
                        <SubmitButton processing={processing}>Buka shift</SubmitButton>
                    </>
                )}
            </Form>
        </AppLayout>
    );
}
