import { Fragment, useState } from 'react';

import Field from '@/components/Field';
import RadioPills from '@/components/RadioPills';
import { formatRupiah, MAX_RUPIAH } from '@/lib/products';
import { cashCount, cashTotal, DENOMINATIONS, SHIFT_LABELS } from '@/lib/shifts';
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

/** The most pieces of one note or coin, as the server allows. */
const MAX_PIECES = 10_000;

interface CashCountFieldsProps {
    /** What the cashier typed for each note and coin, by its value. */
    typed: Record<number, string>;
    onChange: (typed: Record<number, string>) => void;
    errors: Partial<Record<string, string>>;
}

/** Counts the drawer note by note. Hidden fields carry every count, an empty one as none. */
export function CashCountFields({ typed, onChange, errors }: CashCountFieldsProps) {
    const count = cashCount(typed);

    return (
        <fieldset className="flex flex-col gap-3">
            <legend className="text-sm font-medium">Uang di laci</legend>
            <p className="text-sm text-ink/60">
                Tulis berapa lembar atau keping setiap pecahan, termasuk uang awal. Kosongkan yang tidak ada.
            </p>
            <div className="grid grid-cols-[5.5rem_6.5rem_1fr] items-center gap-x-4 gap-y-2 tabular-nums">
                {DENOMINATIONS.map((value, index) => (
                    <Fragment key={value}>
                        <label htmlFor={`cash-${value}`} className="text-sm">
                            {formatRupiah(value)}
                        </label>
                        <input
                            id={`cash-${value}`}
                            type="number"
                            inputMode="numeric"
                            min={0}
                            max={MAX_PIECES}
                            value={typed[value] ?? ''}
                            onChange={(event) => onChange({ ...typed, [value]: event.target.value })}
                            aria-invalid={errors[`cash_count.${value}`] ? true : undefined}
                            autoFocus={index === 0}
                            className="rounded-md bg-ink/[0.06] px-3 py-2 outline-none focus:bg-ink/[0.09] focus:ring-2 focus:ring-pine/40"
                        />
                        <span className="text-right text-sm text-ink/60">
                            {count[value] > 0 && formatRupiah(value * count[value])}
                        </span>
                        <input type="hidden" name={`cash_count[${value}]`} value={count[value]} />
                        {errors[`cash_count.${value}`] && (
                            <span className="col-span-3 text-sm text-brick">{errors[`cash_count.${value}`]}</span>
                        )}
                    </Fragment>
                ))}
            </div>
            <div className="flex items-baseline justify-between border-t border-ink/10 pt-3">
                <span className="text-sm font-medium">Total</span>
                <span className="font-serif text-3xl tabular-nums">{formatRupiah(cashTotal(count))}</span>
            </div>
            {errors.cash_count && <p className="text-sm text-brick">{errors.cash_count}</p>}
        </fieldset>
    );
}
