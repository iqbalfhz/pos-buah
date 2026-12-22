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
}

export default function CustomersIndex({ customers, search }: Props) {
    const addCustomer = (
        <ButtonLink href="/customers/create" icon={Plus}>
            Tambah pelanggan
        </ButtonLink>
    );

    return (
        <AppLayout title="Pelanggan" wide>
            <PageHeader
                title="Pelanggan"
                description="Pelanggan langganan yang boleh bayar belakangan (bon), sisa utang, dan batasnya."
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
                            <th>Nomor HP</th>
                            <th>Catatan</th>
                            <th className="text-right">Sisa utang</th>
                            <th className="text-right">Batas utang</th>
                            <th />
                        </tr>
                    </thead>
                    <tbody>
                        {customers.map((customer) => (
                            <CustomerRow key={customer.id} customer={customer} />
                        ))}
                    </tbody>
                </DataTable>
            )}
        </AppLayout>
    );
}

function CustomerRow({ customer }: { customer: CustomerWithDebt }) {
    return (
        <tr className={customer.is_active ? '' : 'text-ink/45'}>
            <td>
                <span className="flex items-center gap-2">
                    <span className="font-medium">{customer.name}</span>
                    {!customer.is_active && <Badge>Nonaktif</Badge>}
                </span>
            </td>
            <td className="tabular-nums">{customer.phone ?? '—'}</td>
            <td className="max-w-xs">{customer.note ?? '—'}</td>
            <td className="text-right font-medium tabular-nums">
                {customer.debt > 0 ? formatRupiah(customer.debt) : '—'}
            </td>
            <td className="text-right">{formatDebtLimit(customer.debt_limit)}</td>
            <td className="text-right">
                <Link href={`/customers/${customer.id}/edit`} className="font-medium text-pine hover:underline">
                    Ubah
                </Link>
            </td>
        </tr>
    );
}
