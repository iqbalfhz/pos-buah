import { useState } from 'react';

import Field from '@/components/Field';
import RadioPills from '@/components/RadioPills';
import { MAX_RUPIAH } from '@/lib/products';
import { SHIFT_LABELS } from '@/lib/shifts';
import type { ShiftKind } from '@/types';

interface OpeningFieldsProps {
    kinds: ShiftKind[];
    errors: { kind?: string; opening_cash?: string };
}

export function OpeningFields({ kinds, errors }: OpeningFieldsProps) {
    const [kind, setKind] = useState<ShiftKind | ''>(kinds.length === 1 ? kinds[0] : '');

    return (
        <>
            <RadioPills
                legend="Shift"
                name="kind"
                options={kinds.map((value) => ({ value, label: SHIFT_LABELS[value] }))}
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
                max={MAX_RUPIAH}
                error={errors.opening_cash}
                autoFocus
                required
            />
        </>
    );
}

export function CountedCashField({ error }: { error?: string }) {
    return (
        <Field
            label="Uang di laci (Rp)"
            name="counted_cash"
            type="number"
            inputMode="numeric"
            min={0}
            max={MAX_RUPIAH}
            error={error}
            autoFocus
            required
        />
    );
}
