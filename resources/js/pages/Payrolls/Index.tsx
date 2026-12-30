import { Link } from '@inertiajs/react';

import Badge from '@/components/Badge';
import DataTable from '@/components/DataTable';
import EmptyState from '@/components/EmptyState';
import PageHeader from '@/components/PageHeader';
import PayrollLines from '@/components/PayrollLines';
import Section from '@/components/Section';
import ButtonLink from '@/components/ButtonLink';
import TextLink from '@/components/TextLink';
import AppLayout from '@/layouts/AppLayout';
import { initials } from '@/lib/dashboard';
import { describeOvertimePay, describeShiftPay } from '@/lib/payrolls';
import { formatRupiah } from '@/lib/products';
import { formatDays } from '@/lib/reports';
import { formatStoreTime } from '@/lib/shifts';
import type { OwedAdvances, Payroll, UnpaidKaryawan } from '@/types';

const WIDE_ONLY = 'hidden sm:table-cell';

interface Props {
    unpaid: UnpaidKaryawan[];
    payments: Payroll[];
    /** Every karyawan, so each has a way to their kasbon page. */
    advances: OwedAdvances[];
}

export default function PayrollsIndex({ unpaid, payments, advances }: Props) {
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

            <Section title="Kasbon" description="Sisa kasbon dipotong saat gajinya dibayar.">
                {advances.length === 0 ? (
                    <EmptyState>Belum ada akun karyawan.</EmptyState>
                ) : (
                    <ul className="max-w-xl divide-y divide-ink/10 border-y border-ink/10">
                        {advances.map((karyawan) => (
                            <AdvanceRow key={karyawan.id} karyawan={karyawan} />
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
                                <th className={WIDE_ONLY}>Shift tanggal</th>
                                <th className={WIDE_ONLY}>Rincian</th>
                                <th className={WIDE_ONLY}>Dibayar</th>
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
                    <p className="text-brick">{karyawan.waiting_shifts} shift menunggu dicek</p>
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
    // Every shift waits for pemilik, so nothing can be paid yet.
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

function AdvanceRow({ karyawan }: { karyawan: OwedAdvances }) {
    return (
        <li className="flex items-baseline justify-between gap-4 py-3 text-sm">
            <Link href={`/users/${karyawan.id}/advances`} className="font-medium text-pine hover:underline">
                {karyawan.name}
            </Link>
            <span className={`tabular-nums ${karyawan.owed > 0 ? 'font-medium' : 'text-ink/45'}`}>
                {karyawan.owed > 0 ? formatRupiah(karyawan.owed) : 'Tidak ada'}
            </span>
        </li>
    );
}

function PaymentRow({ payment }: { payment: Payroll }) {
    const isCancelled = payment.cancelled_at !== null;
    const days = formatDays(payment.first_day, payment.last_day);

    return (
        <tr className={`align-top ${isCancelled ? 'text-ink/45' : ''}`}>
            <td className="whitespace-normal sm:whitespace-nowrap">
                <span className="flex flex-wrap items-center gap-2">
                    <Link href={`/payrolls/${payment.id}`} className="font-medium text-pine hover:underline">
                        {payment.karyawan}
                    </Link>
                    {isCancelled && <Badge tone="danger">Dibatalkan</Badge>}
                </span>
                <span className="block text-ink/60 sm:hidden">Shift {days}</span>
            </td>
            <td className={`text-right font-medium ${isCancelled ? 'line-through' : ''}`}>
                {formatRupiah(payment.total)}
            </td>
            <td className={WIDE_ONLY}>{days}</td>
            <td className={`min-w-56 whitespace-normal ${WIDE_ONLY}`}>
                <PayrollLines payroll={payment} />
            </td>
            <td className={WIDE_ONLY}>{formatStoreTime(payment.created_at)}</td>
        </tr>
    );
}
