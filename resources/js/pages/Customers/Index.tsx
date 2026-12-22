import { Link } from '@inertiajs/react';
import { CircleAlert, Plus } from 'lucide-react';

import Badge from '@/components/Badge';
import ButtonLink from '@/components/ButtonLink';
import DataTable from '@/components/DataTable';
import EmptyState from '@/components/EmptyState';
import LinkPills from '@/components/LinkPills';
import PageHeader from '@/components/PageHeader';
import SearchForm from '@/components/SearchForm';
import AppLayout from '@/layouts/AppLayout';
import { formatDebtDays, formatDebtLimit } from '@/lib/customers';
import { formatRupiah } from '@/lib/products';
import type { CustomerSort, CustomerWithDebt } from '@/types';

const WIDE_ONLY = 'hidden sm:table-cell';

const SORT_LABELS: Record<CustomerSort, string> = {
    nama: 'Nama',
    utang_terlama: 'Utang paling lama',
};

interface Props {
    customers: CustomerWithDebt[];
    search: string;
    sort: CustomerSort;
    /** Pemilik add and change customers. Karyawan only look up debts, without phone numbers or notes. */
    can_manage: boolean;
}

export default function CustomersIndex({ customers, search, sort, can_manage }: Props) {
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

            <SearchForm action="/customers" search={search} label="Cari pelanggan">
                <input type="hidden" name="sort" value={sort} />
            </SearchForm>

            {customers.length === 0 ? (
                <EmptyState action={!search && addCustomer}>
                    {search ? `Tidak ada pelanggan bernama "${search}".` : 'Belum ada pelanggan.'}
                </EmptyState>
            ) : (
                <>
                    <div className="mb-4 flex items-center gap-3 text-sm">
                        <span className="text-ink/60">Urutkan</span>
                        <LinkPills
                            label="Urutan pelanggan"
                            options={(Object.keys(SORT_LABELS) as CustomerSort[]).map((option) => ({
                                href: sortHref(option, search),
                                label: SORT_LABELS[option],
                                isCurrent: option === sort,
                            }))}
                        />
                    </div>
                    <DataTable>
                        <thead>
                            <tr>
                                <th>Nama</th>
                                {can_manage && (
                                    <>
                                        <th className={WIDE_ONLY}>Nomor HP</th>
                                        <th className={WIDE_ONLY}>Catatan</th>
                                    </>
                                )}
                                <th className="text-right">Sisa utang</th>
                                <th className={`${WIDE_ONLY} text-right`}>Umur utang</th>
                                <th className={`${WIDE_ONLY} text-right`}>Batas utang</th>
                                {can_manage && <th />}
                            </tr>
                        </thead>
                        <tbody>
                            {customers.map((customer) => (
                                <CustomerRow key={customer.id} customer={customer} canManage={can_manage} />
                            ))}
                        </tbody>
                    </DataTable>
                </>
            )}
        </AppLayout>
    );
}

function sortHref(sort: CustomerSort, search: string): string {
    const query = new URLSearchParams({ sort });
    if (search) {
        query.set('search', search);
    }

    return `/customers?${query}`;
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
                    <td className={`${WIDE_ONLY} tabular-nums`}>{customer.phone ?? '—'}</td>
                    <td className={`${WIDE_ONLY} max-w-xs`}>{customer.note ?? '—'}</td>
                </>
            )}
            <td className="text-right tabular-nums">
                <span className="font-medium">{customer.debt > 0 ? formatRupiah(customer.debt) : '—'}</span>
                {customer.debt_days !== null && (
                    <span className="block text-sm sm:hidden">
                        <DebtAge days={customer.debt_days} isOverdue={customer.is_overdue} />
                    </span>
                )}
            </td>
            <td className={`${WIDE_ONLY} text-right tabular-nums`}>
                {customer.debt_days === null ? (
                    '—'
                ) : (
                    <DebtAge days={customer.debt_days} isOverdue={customer.is_overdue} />
                )}
            </td>
            <td className={`${WIDE_ONLY} text-right`}>{formatDebtLimit(customer.debt_limit)}</td>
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

/** Past the days set in Pengaturan, the same bon pemilik see in Perlu dicek. */
function DebtAge({ days, isOverdue }: { days: number; isOverdue: boolean }) {
    if (!isOverdue) {
        return <span className="text-ink/70">{formatDebtDays(days)}</span>;
    }

    return (
        <span className="inline-flex items-center gap-1 font-medium text-brick">
            <CircleAlert size={14} aria-hidden />
            {formatDebtDays(days)}
            <span className="sr-only">, lewat batas</span>
        </span>
    );
}
