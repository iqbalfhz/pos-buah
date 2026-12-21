import { Form, Link, usePage } from '@inertiajs/react';
import { useState } from 'react';

import Field from '@/components/Field';
import LedgerRow from '@/components/LedgerRow';
import ShiftTable from '@/components/ShiftTable';
import SubmitButton from '@/components/SubmitButton';
import AppLayout from '@/layouts/AppLayout';
import { describeOvertimePay, describeShiftPay } from '@/lib/payrolls';
import { formatRupiah, MAX_RUPIAH } from '@/lib/products';
import type { ShiftSummary, User } from '@/types';

interface Props {
    account: User;
    /** Shifts opened after this day wait for the next payment. */
    last_day: string;
    shift_wage: number;
    overtime_wage: number;
    shift_count: number;
    overtime_minutes: number;
    wages: number;
    shifts: ShiftSummary[];
}

export default function UsersPayrollsCreate(props: Props) {
    const { account, last_day, shift_wage, shift_count, shifts } = props;
    const { errors } = usePage().props;

    return (
        <AppLayout title={`Gaji ${account.name}`}>
            <h1 className="font-serif text-4xl">Gaji {account.name}</h1>
            <Form
                key={last_day}
                action={`/users/${account.id}/payrolls/create`}
                method="get"
                className="mt-6 flex items-end gap-3"
            >
                {({ processing }) => (
                    <>
                        <Field
                            label="Dihitung sampai tanggal"
                            name="last_day"
                            type="date"
                            defaultValue={last_day}
                            required
                        />
                        <SubmitButton processing={processing} busyLabel="Menghitung...">
                            Hitung
                        </SubmitButton>
                    </>
                )}
            </Form>

            {/* Up here, because the form is gone when someone else just paid these shifts. */}
            {errors.total && <p className="mt-8 border-l-2 border-brick pl-4 text-sm text-brick">{errors.total}</p>}
            {shift_wage === 0 && (
                <p className="mt-8 border-l-2 border-brick pl-4 text-sm text-brick">
                    Upah per shift belum diisi.{' '}
                    <Link href={`/users/${account.id}/edit`} className="font-medium underline">
                        Isi di akunnya
                    </Link>
                </p>
            )}
            {shift_wage > 0 && shifts.length > 0 && <Payment {...props} />}

            <h2 className="mt-12 font-serif text-2xl">Shift yang belum dibayar</h2>
            {shifts.length > shift_count && (
                <p className="mt-2 text-sm text-ink/60">
                    Ada shift yang ditutup lalu dibuka lagi di hari yang sama. Itu dihitung satu shift.
                </p>
            )}
            <ShiftTable shifts={shifts} />
        </AppLayout>
    );
}

function Payment(props: Props) {
    const { account, last_day, shift_wage, shift_count, overtime_minutes, wages } = props;
    const [bonus, setBonus] = useState('');
    const [deduction, setDeduction] = useState('');
    const total = wages + Number(bonus) - Number(deduction);
    const shiftPay = shift_count * shift_wage;

    return (
        <Form
            action={`/users/${account.id}/payrolls`}
            method="post"
            className="mt-10 grid items-start gap-x-16 gap-y-10 sm:grid-cols-2"
        >
            {({ errors, processing }) => (
                <>
                    <input type="hidden" name="last_day" value={last_day} />
                    <input type="hidden" name="total" value={total} />

                    <div className="flex flex-col gap-5">
                        <Field
                            label="Bonus (Rp), kalau ada"
                            name="bonus"
                            type="number"
                            inputMode="numeric"
                            min={1}
                            max={MAX_RUPIAH}
                            value={bonus}
                            onChange={(event) => setBonus(event.target.value)}
                            error={errors.bonus}
                        />
                        <Field
                            label="Potongan (Rp), kalau ada"
                            name="deduction"
                            type="number"
                            inputMode="numeric"
                            min={1}
                            max={MAX_RUPIAH}
                            value={deduction}
                            onChange={(event) => setDeduction(event.target.value)}
                            error={errors.deduction}
                        />
                        <Field
                            label="Alasan bonus atau potongan"
                            name="note"
                            maxLength={255}
                            error={errors.note}
                            required={bonus !== '' || deduction !== ''}
                        />
                    </div>

                    <div>
                        <dl className="text-sm tabular-nums">
                            <LedgerRow label={describeShiftPay(props)}>{formatRupiah(shiftPay)}</LedgerRow>
                            {overtime_minutes > 0 && (
                                <LedgerRow label={describeOvertimePay(props)}>
                                    {formatRupiah(wages - shiftPay)}
                                </LedgerRow>
                            )}
                            {bonus !== '' && <LedgerRow label="Bonus">{formatRupiah(Number(bonus))}</LedgerRow>}
                            {deduction !== '' && (
                                <LedgerRow label="Potongan">{formatRupiah(-Number(deduction))}</LedgerRow>
                            )}
                            <div className="mt-2 flex items-baseline justify-between gap-4 border-t border-ink/30 pt-3">
                                <dt className="font-medium">Dibayar</dt>
                                <dd className={`font-serif text-3xl ${total < 0 ? 'text-brick' : 'text-pine'}`}>
                                    {formatRupiah(total)}
                                </dd>
                            </div>
                        </dl>

                        {total < 0 && <p className="mt-3 text-sm text-brick">Potongannya lebih besar dari gajinya.</p>}
                        <div className="mt-6">
                            <SubmitButton processing={processing} disabled={total < 0}>
                                Tandai sudah dibayar
                            </SubmitButton>
                        </div>
                        <p className="mt-3 text-sm text-ink/60">
                            Setelah ini angkanya tidak bisa diubah. Kalau ada yang keliru, perbaiki lewat bonus atau
                            potongan di gaji berikutnya.
                        </p>
                    </div>
                </>
            )}
        </Form>
    );
}
