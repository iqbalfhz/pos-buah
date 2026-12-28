import { useState } from 'react';

import RadioPills from '@/components/RadioPills';
import { formatRupiah } from '@/lib/products';
import type { Drawer } from '@/types';

const IN_DRAWER = '1';
const OUTSIDE_DRAWER = '0';

/** How money pemilik pay out, or take back in, is asked for and sent. */
const DIRECTIONS = {
    paying: { legend: 'Uang dari', name: 'from_drawer', outside: 'transfer, atau uang pemilik sendiri' },
    receiving: {
        legend: 'Uang masuk ke',
        name: 'to_drawer',
        outside: 'transfer ke pemilik, atau diterima pemilik sendiri',
    },
};

interface Props {
    /** `null` while no shift is running. */
    drawer: Drawer | null;
    /** Money coming back, like a supplier paying for returned fruit, sent as `to_drawer`. */
    receiving?: boolean;
    error?: string;
}

/** Whether money pemilik pay out leaves the running shift's drawer, sent as `from_drawer`, or money coming back goes into it. */
export default function DrawerSource({ drawer, receiving = false, error }: Props) {
    const direction = DIRECTIONS[receiving ? 'receiving' : 'paying'];
    // Without a running shift there is no drawer to use, so the only choice is made already.
    const [source, setSource] = useState(drawer ? '' : OUTSIDE_DRAWER);
    const sources = [
        ...(drawer ? [{ value: IN_DRAWER, label: 'Laci' }] : []),
        { value: OUTSIDE_DRAWER, label: 'Di luar laci' },
    ];
    const hint = drawer
        ? `Laci shift ${drawer.cashier} seharusnya berisi ${formatRupiah(drawer.expected_cash)}. Di luar laci: ${direction.outside}.`
        : `Belum ada shift yang buka, jadi hanya bisa di luar laci: ${direction.outside}.`;

    return (
        <RadioPills
            legend={direction.legend}
            name={direction.name}
            options={sources}
            value={source}
            onChange={setSource}
            hint={hint}
            error={error}
        />
    );
}
