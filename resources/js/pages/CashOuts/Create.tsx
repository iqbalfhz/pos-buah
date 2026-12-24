import { Form } from '@inertiajs/react';
import { useState } from 'react';

import CashOutTable from '@/components/CashOutTable';
import EmptyState from '@/components/EmptyState';
import Field from '@/components/Field';
import PageHeader from '@/components/PageHeader';
import RadioPills from '@/components/RadioPills';
import Section from '@/components/Section';
import SubmitButton from '@/components/SubmitButton';
import AppLayout from '@/layouts/AppLayout';
import { CASH_OUT_LABELS } from '@/lib/cashOuts';
import { formatRupiah } from '@/lib/products';
import type { CashOutEntry, CashOutKind } from '@/types';

const KIND_OPTIONS: { value: CashOutKind; label: string }[] = [
    { value: 'biaya_toko', label: CASH_OUT_LABELS.biaya_toko },
    { value: 'diambil_pemilik', label: CASH_OUT_LABELS.diambil_pemilik },
];

/** The running shift's drawer. Pemilik may take from a karyawan's. */
interface Drawer {
    shift_id: number;
    cashier: string;
    expected_cash: number;
    /** Oldest first, cancelled ones too. */
    cash_outs: CashOutEntry[];
}

interface Props {
    /** `null` while no shift is running. */
    drawer: Drawer | null;
}

export default function CashOutsCreate({ drawer }: Props) {
    return (
        <AppLayout title="Kas keluar">
            <PageHeader
                title="Kas keluar"
                description="Catat uang yang diambil dari laci, supaya hitungan laci saat tutup shift tetap pas."
            />

            {drawer === null ? (
                <EmptyState>Belum ada shift yang buka, jadi belum ada uang di laci.</EmptyState>
            ) : (
                <>
                    <CashOutForm drawer={drawer} />
                    <Section title="Shift ini">
                        {drawer.cash_outs.length === 0 ? (
                            <EmptyState>Belum ada uang yang diambil dari laci.</EmptyState>
                        ) : (
                            <CashOutTable cashOuts={drawer.cash_outs} />
                        )}
                    </Section>
                </>
            )}
        </AppLayout>
    );
}

function CashOutForm({ drawer }: { drawer: Drawer }) {
    const [kind, setKind] = useState<CashOutKind | ''>('');

    return (
        <Form
            action="/cash-outs"
            method="post"
            resetOnSuccess
            onSuccess={() => setKind('')}
            className="flex max-w-md flex-col gap-5"
        >
            {({ errors, processing }) => (
                <>
                    <p className="text-sm text-ink/70">
                        Laci shift {drawer.cashier} seharusnya berisi {formatRupiah(drawer.expected_cash)}.
                    </p>
                    <RadioPills
                        legend="Jenis"
                        name="kind"
                        options={KIND_OPTIONS}
                        value={kind}
                        onChange={setKind}
                        hint="Biaya toko seperti plastik, es batu, atau parkir mengurangi laba. Uang yang diambil pemilik tidak. Gaji yang dibayar dari laci dicatat sebagai Diambil pemilik, karena gajinya sudah dihitung di halaman Gaji."
                        error={errors.kind}
                    />
                    <Field
                        label="Jumlah (Rp)"
                        name="amount"
                        type="number"
                        inputMode="numeric"
                        min={1}
                        error={errors.amount}
                        required
                    />
                    <Field label="Untuk apa" name="note" maxLength={255} error={errors.note} required />

                    <SubmitButton processing={processing}>Catat kas keluar</SubmitButton>
                </>
            )}
        </Form>
    );
}
