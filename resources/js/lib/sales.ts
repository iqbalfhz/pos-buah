import { formatRupiah } from '@/lib/products';
import type { PaymentMethod } from '@/types';

export const PAYMENT_LABELS: Record<PaymentMethod, string> = {
    cash: 'Tunai',
    qris: 'QRIS',
    transfer: 'Transfer',
};

/** The Rp500 rounding as a signed amount, like +Rp103 or −Rp200. */
export function formatRounding(amount: number): string {
    return amount > 0 ? `+${formatRupiah(amount)}` : formatRupiah(amount);
}

/** Tags the cashier screen kept for "Transaksi baru", so each new sale throws away the old copy. */
export const CASHIER_SCREEN = 'cashier-screen';
