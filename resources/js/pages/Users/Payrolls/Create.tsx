import { Form, Link, usePage } from '@inertiajs/react';
import { useState } from 'react';

import DateFilter from '@/components/DateFilter';
import Field from '@/components/Field';
import LedgerRow from '@/components/LedgerRow';
import Notice from '@/components/Notice';
import PageHeader from '@/components/PageHeader';
import Panel from '@/components/Panel';
import Section from '@/components/Section';
import ShiftTable from '@/components/ShiftTable';
import SubmitButton from '@/components/SubmitButton';
import AppLayout from '@/layouts/AppLayout';
import { advanceToDeduct, describeOvertimePay, describeShiftPay } from '@/lib/payrolls';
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
    /** Kasbon not paid back yet. */
    owed_advances: number;
    shifts: ShiftSummary[];
    /** Paid once pemilik check them or answer their overtime. */
    waiting_shifts: ShiftSummary[];
}

export default function UsersPayrollsCreate(props: Props) {
    const { account, last_day, shift_wage, shift_count, shifts, waiting_shifts } = props;
    const { errors } = usePage().props;

    return (
        <AppLayout title={`Gaji ${account.name}`} wide>
            <PageHeader
                title={`Gaji ${account.name}`}
                description="Semua shift yang belum dibayar sampai tanggal yang dipilih."
                back={{ href: '/payrolls', label: 'Gaji' }}
                actions={
                    <DateFilter
                        action={`/users/${account.id}/payrolls/create`}
                        label="Dihitung sampai tanggal"
                        name="last_day"
                        value={last_day}
                        button="Hitung"
                        busyLabel="Menghitung..."
                    />
                }
            />

            {/* Up here, because the form is gone when someone else just paid these shifts. */}
            {errors.total && (
                <Notice tone="danger" className="mb-6">
                    {errors.total}
                </Notice>
            )}
            {shift_wage === 0 && (
                <Notice tone="danger" className="mb-6">
                    Upah per shift belum diisi.{' '}
                    <Link href={`/users/${account.id}/edit`} className="font-medium underline">
                        Isi di akunnya
                    </Link>
                </Notice>
            )}
            {shift_wage > 0 && shifts.length > 0 && <Payment {...props} />}

            <Section
                title="Shift yang belum dibayar"
                description={
                    shifts.length > shift_count
                        ? 'Ada shift yang ditutup lalu dibuka lagi di hari yang sama. Itu dihitung satu shift.'
                        : undefined
                }
            >
                <ShiftTable shifts={shifts} />
            </Section>

            {waiting_shifts.length > 0 && (
                <Section
                    title="Menunggu dicek"
                    description="Shift offline yang belum dicek dan lembur yang belum disetujui. Shift ini ikut dibayar setelah diputuskan di Rincian."
                >
                    <ShiftTable shifts={waiting_shifts} />
                </Section>
            )}
        </AppLayout>
    );
}

function Payment(props: Props) {
    const { account, last_day, shift_wage, shift_count, overtime_minutes, wages, owed_advances } = props;
    const [bonus, setBonus] = useState('');
    const [deduction, setDeduction] = useState('');
    // Follows bonus and potongan until pemilik type their own amount.
    const [advance, setAdvance] = useState<string | null>(null);
    const wagesLeft = wages + Number(bonus) - Number(deduction);
    const advanceDeduction = advance ?? String(advanceToDeduct(owed_advances, wagesLeft));
    const total = wagesLeft - Number(advanceDeduction);
    const shiftPay = shift_count * shift_wage;

    return (
        <Form
            action={`/users/${account.id}/payrolls`}
            method="post"
            className="grid items-start gap-x-12 gap-y-8 lg:grid-cols-[minmax(0,28rem)_minmax(0,24rem)]"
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
                        {owed_advances > 0 && (
                            <Field
                                label="Potong kasbon (Rp)"
                                name="advance_deduction"
                                type="number"
                                inputMode="numeric"
                                min={0}
                                max={owed_advances}
                                value={advanceDeduction}
                                onChange={(event) => setAdvance(event.target.value)}
                                hint={`Sisa kasbon ${formatRupiah(owed_advances)}. Yang belum dipotong menunggu gaji berikutnya.`}
                                error={errors.advance_deduction}
                            />
                        )}
                    </div>

                    <Panel title="Rincian">
                        <dl className="mt-4 text-sm tabular-nums">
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
                            {Number(advanceDeduction) > 0 && (
                                <LedgerRow label="Potong kasbon">{formatRupiah(-Number(advanceDeduction))}</LedgerRow>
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
                    </Panel>
                </>
            )}
        </Form>
    );
}
