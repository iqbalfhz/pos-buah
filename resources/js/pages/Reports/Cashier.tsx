import PageHeader from '@/components/PageHeader';
import Panel from '@/components/Panel';
import PaymentTotals from '@/components/PaymentTotals';
import Section from '@/components/Section';
import ShiftTable from '@/components/ShiftTable';
import AppLayout from '@/layouts/AppLayout';
import { formatRupiah } from '@/lib/products';
import type { PaymentMethod, ShiftSummary } from '@/types';

interface Props {
    transactions: number;
    payments: Record<PaymentMethod, number>;
    shifts: ShiftSummary[];
}

export default function ReportsCashier({ transactions, payments, shifts }: Props) {
    const sales = payments.cash + payments.qris + payments.transfer;

    return (
        <AppLayout title="Laporan">
            <PageHeader title="Laporan" description="Penjualan Anda hari ini, tanpa transaksi yang dibatalkan." />

            <div className="grid items-start gap-6 sm:grid-cols-2">
                <Panel title="Penjualan">
                    <p className="mt-3 text-5xl font-semibold tracking-tight tabular-nums">{formatRupiah(sales)}</p>
                    <p className="mt-2 text-sm text-ink/60">{transactions} transaksi</p>
                </Panel>
                <Panel title="Uang masuk">
                    <div className="mt-3">
                        <PaymentTotals payments={payments} />
                    </div>
                </Panel>
            </div>

            <Section title="Shift">
                <ShiftTable shifts={shifts} />
            </Section>
        </AppLayout>
    );
}
