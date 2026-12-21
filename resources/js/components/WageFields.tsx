import Field from '@/components/Field';
import { MAX_RUPIAH } from '@/lib/products';

interface Props {
    shiftWage?: number;
    overtimeWage?: number;
    errors: Record<string, string>;
}

export default function WageFields({ shiftWage, overtimeWage, errors }: Props) {
    return (
        <>
            <Field
                label="Upah per shift (Rp)"
                name="shift_wage"
                type="number"
                inputMode="numeric"
                min={0}
                max={MAX_RUPIAH}
                defaultValue={shiftWage}
                error={errors.shift_wage}
                required
            />
            <Field
                label="Upah lembur per jam (Rp), lewat jam 22.00"
                name="overtime_wage"
                type="number"
                inputMode="numeric"
                min={0}
                max={MAX_RUPIAH}
                defaultValue={overtimeWage}
                error={errors.overtime_wage}
                required
            />
        </>
    );
}
