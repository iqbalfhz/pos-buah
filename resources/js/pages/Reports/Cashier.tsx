import PaymentTotals from '@/components/PaymentTotals';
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
            <h1 className="font-serif text-4xl">Penjualan Anda hari ini</h1>

            <p className="mt-6 font-serif text-3xl tabular-nums">{formatRupiah(sales)}</p>
            <p className="mt-1 text-sm text-ink/60">{transactions} transaksi, tanpa yang dibatalkan</p>

            <div className="mt-6 max-w-xs">
                <PaymentTotals payments={payments} />
            </div>

            <h2 className="mt-12 font-serif text-2xl">Shift</h2>
            <ShiftTable shifts={shifts} />
        </AppLayout>
    );
}
