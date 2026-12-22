import { Form } from '@inertiajs/react';

import PageHeader from '@/components/PageHeader';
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
            <PageHeader
                title="Buka shift"
                description="Hitung uang di laci sebelum mulai berjualan. Sebelum jam 15.00 hanya ada Shift 1, mulai jam 15.00 hanya Shift 2."
            />

            <Form
                action="/shifts"
                method="post"
                invalidateCacheTags={CASHIER_SCREEN}
                className="flex max-w-md flex-col gap-5"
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
