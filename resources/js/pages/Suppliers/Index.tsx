import { Link } from '@inertiajs/react';
import { Plus } from 'lucide-react';

import Badge from '@/components/Badge';
import ButtonLink from '@/components/ButtonLink';
import DataTable from '@/components/DataTable';
import EmptyState from '@/components/EmptyState';
import PageHeader from '@/components/PageHeader';
import AppLayout from '@/layouts/AppLayout';
import { formatDebtDays } from '@/lib/customers';
import { formatRupiah } from '@/lib/products';
import type { SupplierWithDebt } from '@/types';

const WIDE_ONLY = 'hidden sm:table-cell';

interface Props {
    /** The store's longest unpaid debt first, then by name. */
    suppliers: SupplierWithDebt[];
}

export default function SuppliersIndex({ suppliers }: Props) {
    const addSupplier = (
        <ButtonLink href="/suppliers/create" icon={Plus}>
            Tambah pemasok
        </ButtonLink>
    );

    return (
        <AppLayout title="Pemasok" wide>
            <PageHeader
                title="Pemasok"
                description="Tempat membeli buah dan paket. Yang paling lama belum dibayar ada di atas. Pilih nama untuk melihat utang dan mencatat pembayaran."
                actions={addSupplier}
            />

            {suppliers.length === 0 ? (
                <EmptyState action={addSupplier}>Belum ada pemasok.</EmptyState>
            ) : (
                <DataTable>
                    <thead>
                        <tr>
                            <th>Nama</th>
                            <th className={WIDE_ONLY}>Nomor HP</th>
                            <th className={WIDE_ONLY}>Catatan</th>
                            <th className="text-right">Sisa utang</th>
                            <th className={`${WIDE_ONLY} text-right`}>Umur utang</th>
                            <th />
                        </tr>
                    </thead>
                    <tbody>
                        {suppliers.map((supplier) => (
                            <SupplierRow key={supplier.id} supplier={supplier} />
                        ))}
                    </tbody>
                </DataTable>
            )}
        </AppLayout>
    );
}

function SupplierRow({ supplier }: { supplier: SupplierWithDebt }) {
    const age = supplier.debt_days === null ? null : formatDebtDays(supplier.debt_days);

    return (
        <tr className={supplier.is_active ? '' : 'text-ink/45'}>
            <td className="whitespace-normal sm:whitespace-nowrap">
                <span className="flex flex-wrap items-center gap-2">
                    <Link href={`/suppliers/${supplier.id}`} className="font-medium text-pine hover:underline">
                        {supplier.name}
                    </Link>
                    {!supplier.is_active && <Badge>Nonaktif</Badge>}
                </span>
            </td>
            <td className={`${WIDE_ONLY} tabular-nums`}>{supplier.phone ?? '—'}</td>
            <td className={`${WIDE_ONLY} max-w-xs truncate`}>{supplier.note ?? '—'}</td>
            <td className="text-right tabular-nums">
                <span className="font-medium">{supplier.debt > 0 ? formatRupiah(supplier.debt) : '—'}</span>
                {age && <span className="block text-sm text-ink/60 sm:hidden">{age}</span>}
            </td>
            <td className={`${WIDE_ONLY} text-right tabular-nums text-ink/70`}>{age ?? '—'}</td>
            <td className="text-right">
                <Link href={`/suppliers/${supplier.id}/edit`} className="font-medium text-ink/60 hover:underline">
                    Ubah
                </Link>
            </td>
        </tr>
    );
}
