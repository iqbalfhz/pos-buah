import { Form } from '@inertiajs/react';

import Badge from '@/components/Badge';
import DateFilter from '@/components/DateFilter';
import EmptyState from '@/components/EmptyState';
import Field from '@/components/Field';
import PageHeader from '@/components/PageHeader';
import Section from '@/components/Section';
import SubmitButton from '@/components/SubmitButton';
import AppLayout from '@/layouts/AppLayout';
import { formatRupiah } from '@/lib/products';
import { formatMonth, formatShortDay } from '@/lib/reports';
import type { Expense } from '@/types';

// The most one cost may be, as the server checks it.
const MAX_AMOUNT = 100_000_000;

interface Props {
    /** The day the month was picked by. */
    date: string;
    /** The month holding `date`. */
    days: { first: string; last: string };
    today: string;
    /** The earliest day a cost noted today may have been paid. */
    earliest: string;
    /** The month's costs, the latest first, cancelled ones too. */
    expenses: Expense[];
    /** Without the cancelled ones. */
    total: number;
}

export default function ExpensesIndex({ date, days, today, earliest, expenses, total }: Props) {
    const month = formatMonth(days.first);

    return (
        <AppLayout title="Biaya di luar laci">
            <PageHeader
                title="Biaya di luar laci"
                description="Sewa, listrik, air, atau bensin yang dibayar dari rekening atau dompet, bukan dari laci. Biayanya mengurangi laba bersih di Laporan, di tanggal bayarnya."
            />

            <ExpenseForm today={today} earliest={earliest} />

            <Section
                title={month}
                description={`Total ${formatRupiah(total)}, tanpa yang dibatalkan.`}
                action={
                    <DateFilter
                        action="/expenses"
                        label="Bulan dari tanggal"
                        name="date"
                        value={date}
                        button="Tampilkan"
                    />
                }
            >
                {expenses.length === 0 ? (
                    <EmptyState>Belum ada biaya di luar laci di {month}.</EmptyState>
                ) : (
                    <ul className="divide-y divide-ink/10 border-y border-ink/10">
                        {expenses.map((expense) => (
                            <ExpenseItem key={expense.id} expense={expense} />
                        ))}
                    </ul>
                )}
            </Section>
        </AppLayout>
    );
}

function ExpenseForm({ today, earliest }: { today: string; earliest: string }) {
    return (
        <Form action="/expenses" method="post" resetOnSuccess className="flex max-w-md flex-col gap-5">
            {({ errors, processing }) => (
                <>
                    <Field
                        label="Jumlah (Rp)"
                        name="amount"
                        type="number"
                        inputMode="numeric"
                        min={1}
                        max={MAX_AMOUNT}
                        error={errors.amount}
                        required
                    />
                    <Field
                        label="Tanggal bayar"
                        name="paid_on"
                        type="date"
                        defaultValue={today}
                        min={earliest}
                        max={today}
                        hint={`Bisa mundur sampai ${formatShortDay(earliest)}.`}
                        error={errors.paid_on}
                        required
                    />
                    <Field label="Untuk apa" name="note" maxLength={255} error={errors.note} required />

                    <SubmitButton processing={processing}>Catat biaya</SubmitButton>
                </>
            )}
        </Form>
    );
}

function ExpenseItem({ expense }: { expense: Expense }) {
    const isStanding = expense.cancelled_at === null;

    return (
        <li className={`py-4 text-sm ${isStanding ? '' : 'text-ink/45'}`}>
            <div className="flex flex-wrap items-baseline justify-between gap-x-4 gap-y-1">
                <span className="font-medium">{expense.note}</span>
                <span className={`tabular-nums ${isStanding ? '' : 'line-through'}`}>
                    {formatRupiah(expense.amount)}
                </span>
            </div>
            <p className={`mt-1 flex flex-wrap items-center gap-2 ${isStanding ? 'text-ink/60' : ''}`}>
                Dibayar {formatShortDay(expense.paid_on)}
                {!isStanding && <Badge tone="danger">Dibatalkan</Badge>}
            </p>
            {isStanding ? (
                <CancelForm expense={expense} />
            ) : (
                <p className="mt-1">Alasan batal: {expense.cancel_reason}</p>
            )}
        </li>
    );
}

function CancelForm({ expense }: { expense: Expense }) {
    return (
        <details className="mt-3">
            <summary className="cursor-pointer font-medium text-brick hover:underline">Batalkan biaya</summary>
            <p className="mt-3 text-ink/70">
                Laba bersih tanggal {formatShortDay(expense.paid_on)} naik lagi {formatRupiah(expense.amount)}.
                Pembatalan tidak bisa diurungkan.
            </p>
            <Form action={`/expenses/${expense.id}/cancellations`} method="post" className="mt-4 flex flex-col gap-5">
                {({ errors, processing }) => (
                    <>
                        <Field label="Alasan" name="reason" maxLength={255} error={errors.reason} required />
                        <SubmitButton processing={processing} busyLabel="Membatalkan..." variant="danger">
                            Batalkan biaya
                        </SubmitButton>
                    </>
                )}
            </Form>
        </details>
    );
}
