import { Link } from '@inertiajs/react';
import { UserPlus } from 'lucide-react';

import Badge from '@/components/Badge';
import ButtonLink from '@/components/ButtonLink';
import DataTable from '@/components/DataTable';
import PageHeader from '@/components/PageHeader';
import AppLayout from '@/layouts/AppLayout';
import { initials } from '@/lib/dashboard';
import { ROLE_LABELS } from '@/lib/users';
import type { Account } from '@/types';

export default function UsersIndex({ accounts }: { accounts: Account[] }) {
    return (
        <AppLayout title="Karyawan">
            <PageHeader
                title="Karyawan"
                description="Akun yang bisa masuk ke kasir. Akun tidak dihapus, cukup dinonaktifkan."
                actions={
                    <ButtonLink href="/users/create" icon={UserPlus}>
                        Tambah karyawan
                    </ButtonLink>
                }
            />

            <DataTable>
                <thead>
                    <tr>
                        <th>Nama</th>
                        <th>Peran</th>
                        <th>PIN offline</th>
                        <th />
                    </tr>
                </thead>
                <tbody>
                    {accounts.map((account) => (
                        <AccountRow key={account.id} account={account} />
                    ))}
                </tbody>
            </DataTable>
        </AppLayout>
    );
}

function AccountRow({ account }: { account: Account }) {
    return (
        <tr className={account.is_active ? '' : 'text-ink/45'}>
            <td>
                <span className="flex items-center gap-3">
                    <span className="grid size-9 shrink-0 place-items-center rounded-full bg-pine/10 text-xs font-semibold text-pine">
                        {initials(account.name)}
                    </span>
                    <span>
                        <span className="flex items-center gap-2 font-medium">
                            {account.name}
                            {!account.is_active && <Badge>Nonaktif</Badge>}
                        </span>
                        <span className="block text-ink/55">@{account.username}</span>
                    </span>
                </span>
            </td>
            <td>{ROLE_LABELS[account.role]}</td>
            <td>{account.has_pin ? 'Sudah diatur' : <span className="text-ink/55">Belum diatur</span>}</td>
            <td className="text-right">
                <Link href={`/users/${account.id}/edit`} className="font-medium text-pine hover:underline">
                    Ubah
                </Link>
            </td>
        </tr>
    );
}
