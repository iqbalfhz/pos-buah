import { useState } from 'react';

import RadioPills from '@/components/RadioPills';
import { formatRupiah } from '@/lib/products';
import type { Drawer } from '@/types';

const FROM_DRAWER = '1';
const OUTSIDE_DRAWER = '0';

interface Props {
    /** `null` while no shift is running. */
    drawer: Drawer | null;
    error?: string;
}

/** Whether money pemilik pay out leaves the running shift's drawer, sent as `from_drawer`. */
export default function DrawerSource({ drawer, error }: Props) {
    // Without a running shift there is no drawer to pay from, so the only choice is made already.
    const [source, setSource] = useState(drawer ? '' : OUTSIDE_DRAWER);
    const sources = [
        ...(drawer ? [{ value: FROM_DRAWER, label: 'Laci' }] : []),
        { value: OUTSIDE_DRAWER, label: 'Di luar laci' },
    ];
    const hint = drawer
        ? `Laci shift ${drawer.cashier} seharusnya berisi ${formatRupiah(drawer.expected_cash)}. Di luar laci: transfer, atau uang pemilik sendiri.`
        : 'Belum ada shift yang buka, jadi hanya bisa di luar laci: transfer, atau uang pemilik sendiri.';

    return (
        <RadioPills
            legend="Uang dari"
            name="from_drawer"
            options={sources}
            value={source}
            onChange={setSource}
            hint={hint}
            error={error}
        />
    );
}
