import { Link } from '@inertiajs/react';
import { Plus } from 'lucide-react';

import Badge from '@/components/Badge';
import ButtonLink from '@/components/ButtonLink';
import DataTable from '@/components/DataTable';
import EmptyState from '@/components/EmptyState';
import PageHeader from '@/components/PageHeader';
import SearchForm from '@/components/SearchForm';
import AppLayout from '@/layouts/AppLayout';
import { formatDebtLimit } from '@/lib/customers';
import { formatRupiah } from '@/lib/products';
import type { CustomerWithDebt } from '@/types';

interface Props {
    customers: CustomerWithDebt[];
    search: string;
    /** Pemilik add and change customers. Karyawan only look up debts, without phone numbers or notes. */
    can_manage: boolean;
}

export default function CustomersIndex({ customers, search, can_manage }: Props) {
    const addCustomer = can_manage && (
        <ButtonLink href="/customers/create" icon={Plus}>
            Tambah pelanggan
        </ButtonLink>
    );

    return (
        <AppLayout title="Pelanggan" wide>
            <PageHeader
                title="Pelanggan"
                description="Pelanggan langganan yang boleh bayar belakangan (bon). Pilih nama untuk melihat sisa utang dan mencatat pembayaran."
                actions={addCustomer}
            />

            <SearchForm action="/customers" search={search} label="Cari pelanggan" />

            {customers.length === 0 ? (
                <EmptyState action={!search && addCustomer}>
                    {search ? `Tidak ada pelanggan bernama "${search}".` : 'Belum ada pelanggan.'}
                </EmptyState>
            ) : (
                <DataTable>
                    <thead>
                        <tr>
                            <th>Nama</th>
                            {can_manage && (
                                <>
                                    <th>Nomor HP</th>
                                    <th>Catatan</th>
                                </>
                            )}
                            <th className="text-right">Sisa utang</th>
                            <th className="text-right">Batas utang</th>
                            {can_manage && <th />}
                        </tr>
                    </thead>
                    <tbody>
                        {customers.map((customer) => (
                            <CustomerRow key={customer.id} customer={customer} canManage={can_manage} />
                        ))}
                    </tbody>
                </DataTable>
            )}
        </AppLayout>
    );
}

function CustomerRow({ customer, canManage }: { customer: CustomerWithDebt; canManage: boolean }) {
    return (
        <tr className={customer.is_active ? '' : 'text-ink/45'}>
            <td>
                <span className="flex items-center gap-2">
                    <Link href={`/customers/${customer.id}`} className="font-medium text-pine hover:underline">
                        {customer.name}
                    </Link>
                    {!customer.is_active && <Badge>Nonaktif</Badge>}
                </span>
            </td>
            {canManage && (
                <>
                    <td className="tabular-nums">{customer.phone ?? '—'}</td>
                    <td className="max-w-xs">{customer.note ?? '—'}</td>
                </>
            )}
            <td className="text-right font-medium tabular-nums">
                {customer.debt > 0 ? formatRupiah(customer.debt) : '—'}
            </td>
            <td className="text-right">{formatDebtLimit(customer.debt_limit)}</td>
            {canManage && (
                <td className="text-right">
                    <Link href={`/customers/${customer.id}/edit`} className="font-medium text-ink/60 hover:underline">
                        Ubah
                    </Link>
                </td>
            )}
        </tr>
    );
}
