import { Link } from '@inertiajs/react';

import AppLayout from '@/layouts/AppLayout';
import { ROLE_LABELS } from '@/lib/users';
import type { Account } from '@/types';

export default function UsersIndex({ accounts }: { accounts: Account[] }) {
    return (
        <AppLayout title="Karyawan">
            <div className="flex flex-wrap items-end justify-between gap-4">
                <h1 className="font-serif text-4xl">Karyawan</h1>
                <Link
                    href="/users/create"
                    className="rounded-full bg-pine px-5 py-2.5 text-sm font-medium text-paper transition-colors hover:bg-pine/90"
                >
                    Tambah karyawan
                </Link>
            </div>

            <div className="mt-8 overflow-x-auto">
                <table className="w-full text-left text-sm whitespace-nowrap">
                    <thead className="border-b border-ink/15 text-ink/60">
                        <tr>
                            <th className="py-2 pr-4 font-medium">Nama</th>
                            <th className="py-2 pr-4 font-medium">Username</th>
                            <th className="py-2 pr-4 font-medium">Peran</th>
                            <th className="py-2 font-medium">PIN offline</th>
                        </tr>
                    </thead>
                    <tbody>
                        {accounts.map((account) => (
                            <AccountRow key={account.id} account={account} />
                        ))}
                    </tbody>
                </table>
            </div>
        </AppLayout>
    );
}

function AccountRow({ account }: { account: Account }) {
    return (
        <tr className={`border-b border-ink/10 ${account.is_active ? '' : 'text-ink/45'}`}>
            <td className="py-3 pr-4">
                <Link href={`/users/${account.id}/edit`} className="font-medium text-pine hover:underline">
                    {account.name}
                </Link>
                {!account.is_active && (
                    <span className="ml-2 rounded-full bg-ink/[0.08] px-2 py-0.5 text-xs">Nonaktif</span>
                )}
            </td>
            <td className="py-3 pr-4">{account.username}</td>
            <td className="py-3 pr-4">{ROLE_LABELS[account.role]}</td>
            <td className="py-3">{account.has_pin ? 'Sudah diatur' : 'Belum diatur'}</td>
        </tr>
    );
}
