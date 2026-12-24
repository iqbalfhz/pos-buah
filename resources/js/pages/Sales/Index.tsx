import { Link } from '@inertiajs/react';
import { ShoppingBasket } from 'lucide-react';

import Badge from '@/components/Badge';
import ButtonLink from '@/components/ButtonLink';
import DataTable from '@/components/DataTable';
import DateFilter from '@/components/DateFilter';
import EmptyState from '@/components/EmptyState';
import PageHeader from '@/components/PageHeader';
import SearchForm from '@/components/SearchForm';
import AppLayout from '@/layouts/AppLayout';
import { formatRupiah } from '@/lib/products';
import { PAYMENT_LABELS } from '@/lib/sales';
import { formatStoreTime } from '@/lib/shifts';
import type { ListedSale } from '@/types';

const WIDE_ONLY = 'hidden sm:table-cell';

interface Props {
    sales: ListedSale[];
    /** The store day shown to pemilik. Karyawan always see their open shift. */
    date: string | null;
    /** What pemilik searched for, on every day instead of the date. */
    search: string | null;
    /** A search lists at most this many receipts, newest first. */
    search_limit: number;
}

export default function SalesIndex({ sales, date, search, search_limit }: Props) {
    const hasMoreMatches = search !== null && sales.length >= search_limit;

    return (
        <AppLayout title="Riwayat">
            <PageHeader
                title="Riwayat transaksi"
                description={describeList(date, search)}
                actions={
                    date !== null && (
                        <DateFilter action="/sales" label="Tanggal" name="date" value={date} button="Tampilkan" />
                    )
                }
            />

            {date !== null && (
                <SearchForm
                    action="/sales"
                    search={search ?? ''}
                    label="Cari struk"
                    placeholder="Nomor struk atau nama pelanggan"
                />
            )}

            {hasMoreMatches && (
                <p className="mb-4 text-sm text-ink/60">
                    Hanya {search_limit} struk terbaru yang tampil. Ketik lebih lengkap untuk mempersempit.
                </p>
            )}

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
                    {describeEmptyList(date, search)}
                </EmptyState>
            ) : (
                <DataTable>
                    <thead>
                        <tr>
                            <th>Nomor struk</th>
                            <th className="text-right">Total</th>
                            <th className={WIDE_ONLY}>Bayar</th>
                            <th className={WIDE_ONLY}>Waktu</th>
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

function describeList(date: string | null, search: string | null): string {
    if (date === null) {
        return 'Transaksi selama shift ini.';
    }

    return search === null
        ? 'Transaksi di tanggal yang dipilih.'
        : 'Struk yang cocok dari semua tanggal, terbaru di atas.';
}

function describeEmptyList(date: string | null, search: string | null): string {
    if (date === null) {
        return 'Belum ada transaksi di shift ini.';
    }

    return search === null ? 'Tidak ada transaksi di tanggal ini.' : `Tidak ada struk yang cocok dengan "${search}".`;
}

function SaleRow({ sale }: { sale: ListedSale }) {
    const isVoided = sale.voided_at !== null;
    const payment = PAYMENT_LABELS[sale.payment_method];
    const time = formatStoreTime(sale.created_at);

    return (
        <tr className={isVoided ? 'text-ink/45' : ''}>
            <td className="whitespace-normal sm:whitespace-nowrap">
                <span className="flex flex-wrap items-center gap-2">
                    <Link href={`/sales/${sale.id}`} className="font-medium text-pine hover:underline">
                        {sale.number}
                    </Link>
                    {isVoided && <Badge tone="danger">Dibatalkan</Badge>}
                </span>
                <span className="block text-ink/60 sm:hidden">
                    {sale.customer === null ? payment : `${payment} ${sale.customer}`}, {time}
                </span>
            </td>
            <td className={`text-right ${isVoided ? 'line-through' : ''}`}>{formatRupiah(sale.total)}</td>
            <td className={WIDE_ONLY}>
                {payment}
                {sale.customer !== null && <span className="block text-xs text-ink/60">{sale.customer}</span>}
            </td>
            <td className={WIDE_ONLY}>{time}</td>
        </tr>
    );
}
