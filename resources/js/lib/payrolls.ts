import { formatRupiah } from '@/lib/products';
import { formatDuration } from '@/lib/reports';
import type { Payroll } from '@/types';

export function describeShiftPay({ shift_count, shift_wage }: Pick<Payroll, 'shift_count' | 'shift_wage'>): string {
    return shift_wage > 0 ? `${shift_count} shift × ${formatRupiah(shift_wage)}` : `${shift_count} shift`;
}

export function describeOvertimePay({
    overtime_minutes,
    overtime_wage,
}: Pick<Payroll, 'overtime_minutes' | 'overtime_wage'>): string {
    const overtime = `Lembur ${formatDuration(overtime_minutes)}`;

    return overtime_wage > 0 ? `${overtime} × ${formatRupiah(overtime_wage)} per jam` : overtime;
}

/** All the kasbon still owed, or as much as the wages left after bonus and potongan cover. */
export function advanceToDeduct(owed: number, wagesLeft: number): number {
    return Math.max(0, Math.min(owed, wagesLeft));
}
