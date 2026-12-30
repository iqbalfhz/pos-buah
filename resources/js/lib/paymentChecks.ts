import { formatRupiah } from '@/lib/products';
import { formatShortDay } from '@/lib/reports';
import type { BankPayment, UncheckedDay } from '@/types';

/** What a day's payments brought by each method, and how many of those pemilik should tick were ticked. */
export function checkTotals(payments: BankPayment[]) {
    const toCheck = payments.filter((payment) => !payment.is_before_checks);

    return {
        qris: totalOf(payments.filter((payment) => payment.method === 'qris')),
        transfer: totalOf(payments.filter((payment) => payment.method === 'transfer')),
        checked: toCheck.filter((payment) => payment.check !== null).length,
        toCheck: toCheck.length,
    };
}

export function describeUncheckedDay(day: UncheckedDay): string {
    return `QRIS dan transfer ${formatShortDay(day.date)} belum dicek: ${day.count} pembayaran, ${formatRupiah(day.amount)}`;
}

function totalOf(payments: BankPayment[]): number {
    return payments.reduce((total, payment) => total + payment.amount, 0);
}
