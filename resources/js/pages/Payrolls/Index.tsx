import { Link } from '@inertiajs/react';

import AppLayout from '@/layouts/AppLayout';
import { describeShiftPay, describeOvertimePay } from '@/lib/payrolls';
import { formatRupiah } from '@/lib/products';
import { formatDays } from '@/lib/reports';
import { formatStoreTime } from '@/lib/shifts';
import type { Payroll, UnpaidKaryawan } from '@/types';

interface Props {
    unpaid: UnpaidKaryawan[];
    payments: Payroll[];
}

export default function PayrollsIndex({ unpaid, payments }: Props) {
    return (
        <AppLayout title="Gaji">
            <h1 className="font-serif text-4xl">Gaji</h1>

            <h2 className="mt-10 font-serif text-2xl">Belum dibayar</h2>
            {unpaid.length === 0 ? (
                <p className="mt-3 text-sm text-ink/60">Semua shift karyawan sudah dibayar.</p>
            ) : (
                <ul className="mt-3">
                    {unpaid.map((karyawan) => (
                        <UnpaidRow key={karyawan.id} karyawan={karyawan} />
                    ))}
                </ul>
            )}

            <h2 className="mt-12 font-serif text-2xl">Sudah dibayar</h2>
            {payments.length === 0 ? (
                <p className="mt-3 text-sm text-ink/60">Belum ada gaji yang dibayar.</p>
            ) : (
                <div className="mt-3 overflow-x-auto">
                    <table className="w-full text-left text-sm whitespace-nowrap">
                        <thead className="border-b border-ink/15 text-ink/60">
                            <tr>
                                <th className="py-2 pr-4 font-medium">Karyawan</th>
                                <th className="py-2 pr-4 text-right font-medium">Jumlah</th>
                                <th className="py-2 pr-4 font-medium">Shift tanggal</th>
                                <th className="py-2 pr-4 font-medium">Rincian</th>
                                <th className="py-2 font-medium">Dibayar</th>
                            </tr>
                        </thead>
                        <tbody>
                            {payments.map((payment) => (
                                <PaymentRow key={payment.id} payment={payment} />
                            ))}
                        </tbody>
                    </table>
                </div>
            )}
        </AppLayout>
    );
}

function UnpaidRow({ karyawan }: { karyawan: UnpaidKaryawan }) {
    const hasWage = karyawan.shift_wage > 0;

    return (
        <li className="flex flex-wrap items-center gap-x-8 gap-y-3 border-b border-ink/10 py-4 tabular-nums">
            <div className="min-w-48 flex-1">
                <p className="font-medium">{karyawan.name}</p>
                <p className="mt-0.5 text-sm text-ink/60">{describeShiftPay(karyawan)}</p>
                {karyawan.overtime_minutes > 0 && (
                    <p className="text-sm text-ink/60">{describeOvertimePay(karyawan)}</p>
                )}
            </div>
            {hasWage ? (
                <>
                    <p className="font-serif text-2xl">{formatRupiah(karyawan.wages)}</p>
                    <Link
                        href={`/users/${karyawan.id}/payrolls/create`}
                        className="rounded-full bg-pine px-5 py-2.5 text-sm font-medium text-paper transition-colors hover:bg-pine/90"
                    >
                        Bayar
                    </Link>
                </>
            ) : (
                <Link href={`/users/${karyawan.id}/edit`} className="text-sm font-medium text-pine hover:underline">
                    Isi upahnya dulu
                </Link>
            )}
        </li>
    );
}

function PaymentRow({ payment }: { payment: Payroll }) {
    return (
        <tr className="border-b border-ink/10 align-top tabular-nums">
            <td className="py-3 pr-4 font-medium">{payment.karyawan}</td>
            <td className="py-3 pr-4 text-right font-medium">{formatRupiah(payment.total)}</td>
            <td className="py-3 pr-4">{formatDays(payment.first_day, payment.last_day)}</td>
            <td className="min-w-56 py-3 pr-4 whitespace-normal">
                {describeShiftPay(payment)}
                {payment.overtime_minutes > 0 && <span className="block">{describeOvertimePay(payment)}</span>}
                {payment.bonus > 0 && <span className="block">Bonus {formatRupiah(payment.bonus)}</span>}
                {payment.deduction > 0 && <span className="block">Potongan {formatRupiah(payment.deduction)}</span>}
                {payment.note && <span className="block text-ink/60">{payment.note}</span>}
            </td>
            <td className="py-3">{formatStoreTime(payment.created_at)}</td>
        </tr>
    );
}
