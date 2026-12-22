import { Form, Link, usePage } from '@inertiajs/react';
import { Pencil } from 'lucide-react';
import { useState } from 'react';

import Badge from '@/components/Badge';
import ButtonLink from '@/components/ButtonLink';
import DataTable from '@/components/DataTable';
import EmptyState from '@/components/EmptyState';
import { Figure, FigureRow } from '@/components/Figures';
import PageHeader from '@/components/PageHeader';
import Panel from '@/components/Panel';
import RadioPills from '@/components/RadioPills';
import Section from '@/components/Section';
import SubmitButton from '@/components/SubmitButton';
import AppLayout from '@/layouts/AppLayout';
import { formatDebtLimit } from '@/lib/customers';
import { formatRupiah } from '@/lib/products';
import { PAYMENT_LABELS } from '@/lib/sales';
import { formatStoreTime } from '@/lib/shifts';
import type { Customer, DebtPayment, SharedProps } from '@/types';

type DebtPaymentMethod = DebtPayment['payment_method'];

/** Cash goes into a shift's drawer, so pemilik without a shift take only QRIS or transfer. */
const METHODS_ON_SHIFT: DebtPaymentMethod[] = ['cash', 'qris', 'transfer'];
const METHODS_WITHOUT_SHIFT: DebtPaymentMethod[] = ['qris', 'transfer'];

interface Props {
    /** Without phone and note for karyawan. */
    customer: Customer;
    debt: number;
    /** The latest payments, newest first. */
    payments: DebtPayment[];
    can_manage: boolean;
}

export default function CustomersShow({ customer, debt, payments, can_manage }: Props) {
    const contact = [customer.phone, customer.note].filter(Boolean).join(' · ');
    const hasDescription = contact !== '' || !customer.is_active;

    return (
        <AppLayout title={customer.name}>
            <PageHeader
                title={customer.name}
                description={
                    hasDescription && (
                        <span className="flex flex-wrap items-center gap-x-3 gap-y-1">
                            {contact}
                            {!customer.is_active && <Badge>Nonaktif, tidak bisa bon lagi</Badge>}
                        </span>
                    )
                }
                back={{ href: '/customers', label: 'Pelanggan' }}
                actions={
                    can_manage && (
                        <ButtonLink href={`/customers/${customer.id}/edit`} variant="secondary" icon={Pencil}>
                            Ubah
                        </ButtonLink>
                    )
                }
            />

            <FigureRow label="Utang" className="mb-10">
                <Figure label="Sisa utang" value={formatRupiah(debt)} isHero />
                <Figure label="Batas utang" value={formatDebtLimit(customer.debt_limit)} />
            </FigureRow>

            {debt > 0 ? (
                <PaymentForm customer={customer} debt={debt} />
            ) : (
                <p className="text-ink/60">{customer.name} sedang tidak punya utang.</p>
            )}

            <Section title="Pembayaran terakhir">
                {payments.length === 0 ? (
                    <EmptyState>Belum ada pembayaran.</EmptyState>
                ) : (
                    <PaymentTable payments={payments} />
                )}
            </Section>
        </AppLayout>
    );
}

function PaymentForm({ customer, debt }: { customer: Customer; debt: number }) {
    const { shift } = usePage<SharedProps>().props;
    const methods = shift ? METHODS_ON_SHIFT : METHODS_WITHOUT_SHIFT;
    const [amount, setAmount] = useState('');
    const [method, setMethod] = useState<DebtPaymentMethod>(methods[0]);

    return (
        <Panel title="Catat pembayaran" className="max-w-md">
            <Form action="/debt-payments" method="post" className="mt-5 flex flex-col gap-5">
                {({ errors, processing }) => (
                    <>
                        <input type="hidden" name="customer_id" value={customer.id} />
                        <AmountField debt={debt} amount={amount} onChange={setAmount} error={errors.amount} />
                        <RadioPills
                            legend="Cara bayar"
                            name="payment_method"
                            options={methods.map((value) => ({ value, label: PAYMENT_LABELS[value] }))}
                            value={method}
                            onChange={setMethod}
                            hint={
                                shift ? undefined : 'Tunai bisa dicatat setelah buka shift, karena uangnya masuk laci.'
                            }
                            error={errors.payment_method}
                        />
                        <SubmitButton processing={processing}>Catat dan cetak struk</SubmitButton>
                    </>
                )}
            </Form>
        </Panel>
    );
}

interface AmountFieldProps {
    debt: number;
    amount: string;
    onChange: (amount: string) => void;
    error?: string;
}

function AmountField({ debt, amount, onChange, error }: AmountFieldProps) {
    return (
        <div className="flex flex-col gap-1.5">
            <label htmlFor="amount" className="text-sm font-medium">
                Jumlah dibayar (Rp)
            </label>
            <div className="flex gap-2">
                <input
                    id="amount"
                    type="number"
                    inputMode="numeric"
                    min={1}
                    max={debt}
                    name="amount"
                    value={amount}
                    onChange={(event) => onChange(event.target.value)}
                    aria-invalid={error ? true : undefined}
                    className="min-w-0 flex-1 rounded-md bg-ink/[0.06] px-4 py-3 tabular-nums outline-none focus:bg-ink/[0.09] focus:ring-2 focus:ring-pine/40"
                    required
                />
                <button
                    type="button"
                    onClick={() => onChange(String(debt))}
                    className="rounded-full px-4 text-sm font-medium text-pine hover:bg-pine/10"
                >
                    Lunas
                </button>
            </div>
            <DebtAfter debt={debt} amount={amount} />
            {error && <span className="text-sm text-brick">{error}</span>}
        </div>
    );
}

/** What the customer still owes once they pay the amount typed. */
function DebtAfter({ debt, amount }: { debt: number; amount: string }) {
    if (amount === '') {
        return <span className="text-sm text-ink/60">Boleh dicicil, paling banyak {formatRupiah(debt)}.</span>;
    }

    const debtAfter = debt - Number(amount);
    if (debtAfter < 0) {
        return <span className="text-sm text-brick">Lebih dari sisa utang {formatRupiah(debt)}.</span>;
    }

    return (
        <span className="text-sm text-ink/60">
            {debtAfter === 0 ? 'Utangnya lunas.' : `Sisa utang setelah ini ${formatRupiah(debtAfter)}.`}
        </span>
    );
}

function PaymentTable({ payments }: { payments: DebtPayment[] }) {
    return (
        <DataTable>
            <thead>
                <tr>
                    <th>Waktu</th>
                    <th>Cara bayar</th>
                    <th className="text-right">Dibayar</th>
                    <th className="text-right">Sisa utang setelahnya</th>
                    <th />
                </tr>
            </thead>
            <tbody>
                {payments.map((payment) => (
                    <tr key={payment.id} className={payment.cancelled_at ? 'text-ink/45' : ''}>
                        <td>{formatStoreTime(payment.created_at)}</td>
                        <td>
                            <span className="flex items-center gap-2">
                                {PAYMENT_LABELS[payment.payment_method]}
                                {payment.cancelled_at && <Badge tone="danger">Dibatalkan</Badge>}
                            </span>
                        </td>
                        <td className="text-right font-medium">{formatRupiah(payment.amount)}</td>
                        <td className="text-right">{formatRupiah(payment.customer_debt)}</td>
                        <td className="text-right">
                            <Link
                                href={`/debt-payments/${payment.id}`}
                                className="font-medium text-pine hover:underline"
                            >
                                Struk
                            </Link>
                        </td>
                    </tr>
                ))}
            </tbody>
        </DataTable>
    );
}
