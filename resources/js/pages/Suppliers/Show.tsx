import { Form, Link } from '@inertiajs/react';
import { Pencil } from 'lucide-react';
import { useState } from 'react';

import Badge from '@/components/Badge';
import ButtonLink from '@/components/ButtonLink';
import DataTable from '@/components/DataTable';
import DebtAmountField from '@/components/DebtAmountField';
import DrawerSource from '@/components/DrawerSource';
import EmptyState from '@/components/EmptyState';
import { Figure, FigureRow } from '@/components/Figures';
import PageHeader from '@/components/PageHeader';
import Panel from '@/components/Panel';
import Section from '@/components/Section';
import SubmitButton from '@/components/SubmitButton';
import AppLayout from '@/layouts/AppLayout';
import { formatQuantity, formatRupiah } from '@/lib/products';
import { formatStoreTime } from '@/lib/shifts';
import { describeRefund } from '@/lib/supplierReturns';
import type { Drawer, Supplier, SupplierPayment, SupplierReturn, UnpaidStockIn } from '@/types';

// On a phone, the time sits under the product and the total waits for a wider screen, so what is
// left to pay stays in view.
const WIDE_ONLY = 'hidden sm:table-cell';
interface Props {
    supplier: Supplier;
    debt: number;
    /** Oldest first. Payments pay off the oldest stock first. */
    unpaid_stock_in: UnpaidStockIn[];
    /** The latest payments, newest first. */
    payments: SupplierPayment[];
    /** The latest fruit returned to them, newest first. */
    returns: SupplierReturn[];
    /** `null` while no shift is running. */
    drawer: Drawer | null;
}

export default function SuppliersShow({ supplier, debt, unpaid_stock_in, payments, returns, drawer }: Props) {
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

            {returns.length > 0 && (
                <Section
                    title="Retur terakhir"
                    description="Buah yang dikembalikan ke pemasok ini, dengan harga belinya."
                >
                    <ReturnTable returns={returns} />
                </Section>
            )}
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
                        <DrawerSource drawer={drawer} error={errors.from_drawer} />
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

function ReturnTable({ returns }: { returns: SupplierReturn[] }) {
    return (
        <DataTable>
            <thead>
                <tr>
                    <th className={WIDE_ONLY}>Waktu</th>
                    <th>Produk</th>
                    <th className={WIDE_ONLY}>Penggantian</th>
                    <th className="text-right">Nilai</th>
                </tr>
            </thead>
            <tbody>
                {returns.map((supplierReturn) => (
                    <tr
                        key={supplierReturn.id}
                        className={`align-top ${supplierReturn.cancelled_at ? 'text-ink/45' : ''}`}
                    >
                        <td className={WIDE_ONLY}>{formatStoreTime(supplierReturn.created_at)}</td>
                        <td className="whitespace-normal sm:whitespace-nowrap">
                            <Link
                                href={`/stock-entries/${supplierReturn.stock_entry_id}`}
                                className="font-medium text-pine hover:underline"
                            >
                                {supplierReturn.product_name},{' '}
                                {formatQuantity(supplierReturn.sell_by, -supplierReturn.quantity)}
                            </Link>
                            <span className="block text-xs text-ink/60 sm:hidden">
                                {formatStoreTime(supplierReturn.created_at)}
                            </span>
                            <span className="mt-1 block sm:hidden">
                                <ReturnRefund supplierReturn={supplierReturn} />
                            </span>
                        </td>
                        <td className={WIDE_ONLY}>
                            <ReturnRefund supplierReturn={supplierReturn} />
                        </td>
                        <td className="text-right font-medium">{formatRupiah(-supplierReturn.cost)}</td>
                    </tr>
                ))}
            </tbody>
        </DataTable>
    );
}

function ReturnRefund({ supplierReturn }: { supplierReturn: SupplierReturn }) {
    return (
        <span className="flex items-center gap-2">
            {describeRefund(supplierReturn)}
            {supplierReturn.cancelled_at && <Badge tone="danger">Dibatalkan</Badge>}
        </span>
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
