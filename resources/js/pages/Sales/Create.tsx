import { router, usePage } from '@inertiajs/react';
import { useEffect } from 'react';

import Cashier from '@/components/Cashier';
import OfflineLoginCard from '@/components/OfflineLoginCard';
import AppLayout from '@/layouts/AppLayout';
import { forgetOldLogins, saveCashierScreen } from '@/lib/offlineCashier';
import type { BonCustomer, CashierScreen, CurrentShift, OfflineAccount, SharedProps, User } from '@/types';

interface Props extends CashierScreen {
    offline_pass: string;
    offline_accounts: OfflineAccount[];
    customers: BonCustomer[];
}

export default function SalesCreate(props: Props) {
    const { products, settings, last_receipt, offline_pass, offline_accounts, customers } = props;
    // The server opens this page only for someone with an open shift.
    const { user, shift } = usePage<SharedProps & { user: User; shift: CurrentShift }>().props;

    // "Transaksi baru" opens a copy kept since the last receipt, so ask for the prices of right now.
    useEffect(() => {
        router.reload({
            only: ['user', 'products', 'settings', 'last_receipt', 'offline_accounts', 'customers'],
            onNetworkError: () => false,
        });
    }, []);

    useEffect(() => {
        void saveCashierScreen({ products, settings, last_receipt });
    }, [products, settings, last_receipt]);

    useEffect(() => {
        void forgetOldLogins(offline_accounts);
    }, [offline_accounts]);

    return (
        <AppLayout title="Kasir" wide>
            <OfflineLoginCard user={user} offlinePass={offline_pass} />
            <Cashier
                screen={props}
                cashier={{ name: user.name, role: user.role, offline_pass, shift }}
                customers={customers}
            />
        </AppLayout>
    );
}
