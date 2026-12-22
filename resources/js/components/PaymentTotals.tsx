import { formatRupiah } from '@/lib/products';
import { PAYMENT_LABELS } from '@/lib/sales';
import type { PaymentMethod } from '@/types';

const MONEY_IN: PaymentMethod[] = ['cash', 'qris', 'transfer'];

/** Money in by method. Bon is sold but not paid yet, so it stands apart, and only once there is some. */
export default function PaymentTotals({ payments }: { payments: Record<PaymentMethod, number> }) {
    return (
        <dl className="text-sm tabular-nums">
            {MONEY_IN.map((method) => (
                <div key={method} className="flex justify-between gap-4 py-1.5">
                    <dt className="text-ink/60">{PAYMENT_LABELS[method]}</dt>
                    <dd>{formatRupiah(payments[method])}</dd>
                </div>
            ))}
            {payments.bon > 0 && (
                <div className="mt-1 flex justify-between gap-4 border-t border-dashed border-ink/15 pt-2.5">
                    <dt className="text-ink/60">Bon, belum dibayar</dt>
                    <dd>{formatRupiah(payments.bon)}</dd>
                </div>
            )}
        </dl>
    );
}
