import LedgerRow from '@/components/LedgerRow';
import { formatRupiah } from '@/lib/products';
import { PAYMENT_LABELS } from '@/lib/sales';
import type { PaymentMethod, Payments } from '@/types';

const MONEY_IN: PaymentMethod[] = ['cash', 'qris', 'transfer'];

/**
 * Money in by method, bon paid off and order deposits included, and returns paid back taken off. New bon
 * is sold but not paid yet, so it stands apart. Each line under the methods shows only once there is some.
 */
export default function PaymentTotals({ payments }: { payments: Payments }) {
    const hasNotes = payments.bon > 0 || payments.bon_paid > 0 || payments.deposits > 0 || payments.refunds > 0;

    return (
        <div className="text-sm tabular-nums">
            <dl>
                {MONEY_IN.map((method) => (
                    <LedgerRow key={method} label={PAYMENT_LABELS[method]}>
                        {formatRupiah(payments[method])}
                    </LedgerRow>
                ))}
            </dl>
            {hasNotes && (
                <dl className="mt-1 border-t border-dashed border-ink/15 pt-1">
                    {payments.bon_paid > 0 && (
                        <LedgerRow label="Termasuk pelunasan bon">{formatRupiah(payments.bon_paid)}</LedgerRow>
                    )}
                    {payments.deposits > 0 && (
                        <LedgerRow label="Termasuk DP pesanan">{formatRupiah(payments.deposits)}</LedgerRow>
                    )}
                    {payments.refunds > 0 && (
                        <LedgerRow label="Sudah dikurangi retur">{formatRupiah(-payments.refunds)}</LedgerRow>
                    )}
                    {payments.bon > 0 && (
                        <LedgerRow label="Bon baru, belum dibayar">{formatRupiah(payments.bon)}</LedgerRow>
                    )}
                </dl>
            )}
        </div>
    );
}
