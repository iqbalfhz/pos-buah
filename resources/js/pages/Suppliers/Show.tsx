import { Form, Link } from '@inertiajs/react';
import { Pencil } from 'lucide-react';
import { useState } from 'react';

import Badge from '@/components/Badge';
import ButtonLink from '@/components/ButtonLink';
import DataTable from '@/components/DataTable';
import DebtAmountField from '@/components/DebtAmountField';
import EmptyState from '@/components/EmptyState';
import { Figure, FigureRow } from '@/components/Figures';
import PageHeader from '@/components/PageHeader';
import Panel from '@/components/Panel';
import RadioPills from '@/components/RadioPills';
import Section from '@/components/Section';
import SubmitButton from '@/components/SubmitButton';
import AppLayout from '@/layouts/AppLayout';
import { formatQuantity, formatRupiah } from '@/lib/products';
import { formatStoreTime } from '@/lib/shifts';
import type { Supplier, SupplierPayment, UnpaidStockIn } from '@/types';

// On a phone, the time sits under the product and the total waits for a wider screen, so what is
// left to pay stays in view.
const WIDE_ONLY = 'hidden sm:table-cell';
const FROM_DRAWER = '1';
const OUTSIDE_DRAWER = '0';

/** The running shift's drawer, whoever runs it. */
interface Drawer {
    cashier: string;
    expected_cash: number;
}

interface Props {
    supplier: Supplier;
    debt: number;
    /** Oldest first. Payments pay off the oldest stock first. */
    unpaid_stock_in: UnpaidStockIn[];
    /** The latest payments, newest first. */
    payments: SupplierPayment[];
    /** `null` while no shift is running. */
    drawer: Drawer | null;
}

export default function SuppliersShow({ supplier, debt, unpaid_stock_in, payments, drawer }: Props) {
    const contact = [supplier.phone, supplier.note].filter(Boolean).join(' · ');
    const hasDescription = contact !== '' || !supplier.is_active;

    return (
        <AppLayout title={supplier.name}>
            <PageHeader
                title={supplier.name}
                description={
                    hasDescription && (
                        <span className="flex flex-wrap items-center gap-x-3 gap-y-1">
                            {contact}
                            {!supplier.is_active && <Badge>Nonaktif, tidak bisa dipilih di Stok masuk</Badge>}
                        </span>
                    )
                }
                back={{ href: '/suppliers', label: 'Pemasok' }}
                actions={
                    <ButtonLink href={`/suppliers/${supplier.id}/edit`} variant="secondary" icon={Pencil}>
                        Ubah
                    </ButtonLink>
                }
            />

            <FigureRow label="Utang" className="mb-10">
                <Figure label="Sisa utang toko" value={formatRupiah(debt)} isHero />
            </FigureRow>

            {debt > 0 ? (
                <PaymentForm supplier={supplier} debt={debt} drawer={drawer} />
            ) : (
                <p className="text-ink/60">Toko sedang tidak punya utang ke {supplier.name}.</p>
            )}

            {unpaid_stock_in.length > 0 && (
                <Section title="Stok masuk belum lunas" description="Pembayaran melunasi stok masuk paling lama dulu.">
                    <UnpaidStockInTable unpaidStockIn={unpaid_stock_in} />
                </Section>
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

interface PaymentFormProps {
    supplier: Supplier;
    debt: number;
    drawer: Drawer | null;
}

function PaymentForm({ supplier, debt, drawer }: PaymentFormProps) {
    const [amount, setAmount] = useState('');
    // Without a running shift there is no drawer to pay from, so the only choice is made already.
    const [source, setSource] = useState(drawer ? '' : OUTSIDE_DRAWER);
    const sources = [
        ...(drawer ? [{ value: FROM_DRAWER, label: 'Laci' }] : []),
        { value: OUTSIDE_DRAWER, label: 'Di luar laci' },
    ];
    const hint = drawer
        ? `Laci shift ${drawer.cashier} seharusnya berisi ${formatRupiah(drawer.expected_cash)}. Di luar laci: transfer, atau uang pemilik sendiri.`
        : 'Belum ada shift yang buka, jadi hanya bisa di luar laci: transfer, atau uang pemilik sendiri.';

    return (
        <Panel title="Catat pembayaran" className="max-w-md">
            <Form
                action="/supplier-payments"
                method="post"
                onSuccess={() => setAmount('')}
                className="mt-5 flex flex-col gap-5"
            >
                {({ errors, processing }) => (
                    <>
                        <input type="hidden" name="supplier_id" value={supplier.id} />
                        <DebtAmountField debt={debt} amount={amount} onChange={setAmount} error={errors.amount} />
                        <RadioPills
                            legend="Uang dari"
                            name="from_drawer"
                            options={sources}
                            value={source}
                            onChange={setSource}
                            hint={hint}
                            error={errors.from_drawer}
                        />
                        <SubmitButton processing={processing}>Catat pembayaran</SubmitButton>
                    </>
                )}
            </Form>
        </Panel>
    );
}

function UnpaidStockInTable({ unpaidStockIn }: { unpaidStockIn: UnpaidStockIn[] }) {
    return (
        <DataTable>
            <thead>
                <tr>
                    <th className={WIDE_ONLY}>Waktu</th>
                    <th>Produk</th>
                    <th className={`${WIDE_ONLY} text-right`}>Total</th>
                    <th className="text-right">Belum dibayar</th>
                </tr>
            </thead>
            <tbody>
                {unpaidStockIn.map((stockIn) => (
                    <tr key={stockIn.id} className="align-top">
                        <td className={WIDE_ONLY}>{formatStoreTime(stockIn.created_at)}</td>
                        <td className="whitespace-normal sm:whitespace-nowrap">
                            <Link
                                href={`/stock-entries/${stockIn.id}`}
                                className="font-medium text-pine hover:underline"
                            >
                                {stockIn.product_name}, {formatQuantity(stockIn.sell_by, stockIn.quantity)}
                            </Link>
                            <span className="block text-xs text-ink/60 sm:hidden">
                                {formatStoreTime(stockIn.created_at)}
                            </span>
                        </td>
                        <td className={`${WIDE_ONLY} text-right`}>{formatRupiah(stockIn.cost)}</td>
                        <td className="text-right font-medium">{formatRupiah(stockIn.remaining)}</td>
                    </tr>
                ))}
            </tbody>
        </DataTable>
    );
}

function PaymentTable({ payments }: { payments: SupplierPayment[] }) {
    return (
        <DataTable>
            <thead>
                <tr>
                    <th>Waktu</th>
                    <th className={WIDE_ONLY}>Uang dari</th>
                    <th className="text-right">Dibayar</th>
                    <th />
                </tr>
            </thead>
            <tbody>
                {payments.map((payment) => (
                    <tr key={payment.id} className={`align-top ${payment.cancelled_at ? 'text-ink/45' : ''}`}>
                        <td className="whitespace-normal sm:whitespace-nowrap">
                            {formatStoreTime(payment.created_at)}
                            <span className="mt-1 block sm:hidden">
                                <PaymentSource payment={payment} />
                            </span>
                        </td>
                        <td className={WIDE_ONLY}>
                            <PaymentSource payment={payment} />
                        </td>
                        <td className="text-right font-medium">{formatRupiah(payment.amount)}</td>
                        <td className="text-right">
                            <Link
                                href={`/supplier-payments/${payment.id}`}
                                className="font-medium text-pine hover:underline"
                            >
                                Rincian
                            </Link>
                        </td>
                    </tr>
                ))}
            </tbody>
        </DataTable>
    );
}

function PaymentSource({ payment }: { payment: SupplierPayment }) {
    return (
        <span className="flex items-center gap-2">
            {payment.shift_id === null ? 'Di luar laci' : 'Laci'}
            {payment.cancelled_at && <Badge tone="danger">Dibatalkan</Badge>}
        </span>
    );
}
