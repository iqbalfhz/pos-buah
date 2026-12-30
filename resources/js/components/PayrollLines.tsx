import { describeOvertimePay, describeShiftPay } from '@/lib/payrolls';
import { formatRupiah } from '@/lib/products';
import type { Payroll } from '@/types';

/** What a payment is made of, one line each. */
export default function PayrollLines({ payroll }: { payroll: Payroll }) {
    return (
        <>
            {describeShiftPay(payroll)}
            {payroll.overtime_minutes > 0 && <span className="block">{describeOvertimePay(payroll)}</span>}
            {payroll.bonus > 0 && <span className="block">Bonus {formatRupiah(payroll.bonus)}</span>}
            {payroll.deduction > 0 && <span className="block">Potongan {formatRupiah(payroll.deduction)}</span>}
            {payroll.advance_deduction > 0 && (
                <span className="block">Potong kasbon {formatRupiah(payroll.advance_deduction)}</span>
            )}
            {payroll.note && <span className="block text-ink/60">{payroll.note}</span>}
        </>
    );
}
