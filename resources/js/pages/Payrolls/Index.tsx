import DataTable from '@/components/DataTable';
import EmptyState from '@/components/EmptyState';
import PageHeader from '@/components/PageHeader';
import Section from '@/components/Section';
import ButtonLink from '@/components/ButtonLink';
import TextLink from '@/components/TextLink';
import AppLayout from '@/layouts/AppLayout';
import { initials } from '@/lib/dashboard';
import { describeOvertimePay, describeShiftPay } from '@/lib/payrolls';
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
        <AppLayout title="Gaji" wide>
            <PageHeader title="Gaji" description="Upah dihitung per shift, ditambah lembur per jam lewat jam 22.00." />

            <Section title="Belum dibayar">
                {unpaid.length === 0 ? (
                    <EmptyState>Semua shift karyawan sudah dibayar.</EmptyState>
                ) : (
                    <ul className="grid gap-4 sm:grid-cols-2 xl:grid-cols-3">
                        {unpaid.map((karyawan) => (
                            <UnpaidCard key={karyawan.id} karyawan={karyawan} />
                        ))}
                    </ul>
                )}
            </Section>

            <Section title="Sudah dibayar">
                {payments.length === 0 ? (
                    <EmptyState>Belum ada gaji yang dibayar.</EmptyState>
                ) : (
                    <DataTable>
                        <thead>
                            <tr>
                                <th>Karyawan</th>
                                <th className="text-right">Jumlah</th>
                                <th>Shift tanggal</th>
                                <th>Rincian</th>
                                <th>Dibayar</th>
                            </tr>
                        </thead>
                        <tbody>
                            {payments.map((payment) => (
                                <PaymentRow key={payment.id} payment={payment} />
                            ))}
                        </tbody>
                    </DataTable>
                )}
            </Section>
        </AppLayout>
    );
}

function UnpaidCard({ karyawan }: { karyawan: UnpaidKaryawan }) {
    return (
        <li className="flex flex-col rounded-xl bg-white/70 p-5 ring-1 ring-ink/10">
            <div className="flex items-center gap-3">
                <span className="grid size-9 shrink-0 place-items-center rounded-full bg-pine/10 text-xs font-semibold text-pine">
                    {initials(karyawan.name)}
                </span>
                <p className="font-medium">{karyawan.name}</p>
            </div>
            <div className="mt-4 flex-1 text-sm text-ink/60 tabular-nums">
                {karyawan.shift_count > 0 && <p>{describeShiftPay(karyawan)}</p>}
                {karyawan.overtime_minutes > 0 && <p>{describeOvertimePay(karyawan)}</p>}
                {karyawan.waiting_shifts > 0 && (
                    <p className="text-brick">{karyawan.waiting_shifts} shift offline menunggu dicek</p>
                )}
            </div>
            <UnpaidCardAction karyawan={karyawan} />
        </li>
    );
}

function UnpaidCardAction({ karyawan }: { karyawan: UnpaidKaryawan }) {
    const payPage = `/users/${karyawan.id}/payrolls/create`;

    if (karyawan.shift_wage === 0) {
        return (
            <div className="mt-5">
                <TextLink href={`/users/${karyawan.id}/edit`}>Isi upahnya dulu</TextLink>
            </div>
        );
    }
    // Only offline shifts that wait for pemilik, so nothing can be paid yet.
    if (karyawan.shift_count === 0) {
        return (
            <div className="mt-5">
                <TextLink href={payPage}>Lihat shiftnya</TextLink>
            </div>
        );
    }

    return (
        <div className="mt-5 flex items-end justify-between gap-4">
            <p className="text-2xl font-semibold tracking-tight tabular-nums">{formatRupiah(karyawan.wages)}</p>
            <ButtonLink href={payPage}>Bayar</ButtonLink>
        </div>
    );
}

function PaymentRow({ payment }: { payment: Payroll }) {
    return (
        <tr className="align-top">
            <td className="font-medium">{payment.karyawan}</td>
            <td className="text-right font-medium">{formatRupiah(payment.total)}</td>
            <td>{formatDays(payment.first_day, payment.last_day)}</td>
            <td className="min-w-56 whitespace-normal">
                {describeShiftPay(payment)}
                {payment.overtime_minutes > 0 && <span className="block">{describeOvertimePay(payment)}</span>}
                {payment.bonus > 0 && <span className="block">Bonus {formatRupiah(payment.bonus)}</span>}
                {payment.deduction > 0 && <span className="block">Potongan {formatRupiah(payment.deduction)}</span>}
                {payment.note && <span className="block text-ink/60">{payment.note}</span>}
            </td>
            <td>{formatStoreTime(payment.created_at)}</td>
        </tr>
    );
}
