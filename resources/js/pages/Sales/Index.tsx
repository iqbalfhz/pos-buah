import { Link } from '@inertiajs/react';
import { ShoppingBasket } from 'lucide-react';

import Badge from '@/components/Badge';
import ButtonLink from '@/components/ButtonLink';
import DataTable from '@/components/DataTable';
import DateFilter from '@/components/DateFilter';
import EmptyState from '@/components/EmptyState';
import PageHeader from '@/components/PageHeader';
import AppLayout from '@/layouts/AppLayout';
import { formatRupiah } from '@/lib/products';
import { PAYMENT_LABELS } from '@/lib/sales';
import { formatStoreTime } from '@/lib/shifts';
import type { Sale } from '@/types';

interface Props {
    sales: Sale[];
    /** The store day shown to pemilik. Karyawan always see their open shift. */
    date: string | null;
}

export default function SalesIndex({ sales, date }: Props) {
    return (
        <AppLayout title="Riwayat">
            <PageHeader
                title="Riwayat transaksi"
                description={date === null ? 'Transaksi selama shift ini.' : 'Transaksi di tanggal yang dipilih.'}
                actions={
                    date !== null && (
                        <DateFilter action="/sales" label="Tanggal" name="date" value={date} button="Tampilkan" />
                    )
                }
            />

            {sales.length === 0 ? (
                <EmptyState
                    action={
                        date === null && (
                            <ButtonLink href="/sales/create" icon={ShoppingBasket}>
                                Buka kasir
                            </ButtonLink>
                        )
                    }
                >
                    {date === null ? 'Belum ada transaksi di shift ini.' : 'Tidak ada transaksi di tanggal ini.'}
                </EmptyState>
            ) : (
                <DataTable>
                    <thead>
                        <tr>
                            <th>Nomor struk</th>
                            <th className="text-right">Total</th>
                            <th>Bayar</th>
                            <th>Waktu</th>
                        </tr>
                    </thead>
                    <tbody>
                        {sales.map((sale) => (
                            <SaleRow key={sale.id} sale={sale} />
                        ))}
                    </tbody>
                </DataTable>
            )}
        </AppLayout>
    );
}

function SaleRow({ sale }: { sale: Sale }) {
    const isVoided = sale.voided_at !== null;

    return (
        <tr className={isVoided ? 'text-ink/45' : ''}>
            <td>
                <span className="flex items-center gap-2">
                    <Link href={`/sales/${sale.id}`} className="font-medium text-pine hover:underline">
                        {sale.number}
                    </Link>
                    {isVoided && <Badge tone="danger">Dibatalkan</Badge>}
                </span>
            </td>
            <td className={`text-right ${isVoided ? 'line-through' : ''}`}>{formatRupiah(sale.total)}</td>
            <td>{PAYMENT_LABELS[sale.payment_method]}</td>
            <td>{formatStoreTime(sale.created_at)}</td>
        </tr>
    );
}
