import { formatRupiah } from '@/lib/products';
import { PAYMENT_LABELS } from '@/lib/sales';
import type { PaymentMethod } from '@/types';

const METHODS: PaymentMethod[] = ['cash', 'qris', 'transfer'];

export default function PaymentTotals({ payments }: { payments: Record<PaymentMethod, number> }) {
    return (
        <dl className="text-sm tabular-nums">
            {METHODS.map((method) => (
                <div key={method} className="flex justify-between gap-4 py-1.5">
                    <dt className="text-ink/60">{PAYMENT_LABELS[method]}</dt>
                    <dd>{formatRupiah(payments[method])}</dd>
                </div>
            ))}
        </dl>
    );
}
