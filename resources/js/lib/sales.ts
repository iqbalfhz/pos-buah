import { formatRupiah } from '@/lib/products';
import type { PaymentMethod } from '@/types';

export const PAYMENT_LABELS: Record<PaymentMethod, string> = {
    cash: 'Tunai',
    qris: 'QRIS',
    transfer: 'Transfer',
};

/** The Rp500 rounding as a signed amount, like +Rp103 or −Rp200. */
export function formatRounding(amount: number): string {
    if (amount === 0) {
        return formatRupiah(0);
    }

    return `${amount > 0 ? '+' : '−'}${formatRupiah(Math.abs(amount))}`;
}
