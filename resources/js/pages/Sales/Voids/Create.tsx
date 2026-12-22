import { Form } from '@inertiajs/react';

import Field from '@/components/Field';
import PageHeader from '@/components/PageHeader';
import SubmitButton from '@/components/SubmitButton';
import AppLayout from '@/layouts/AppLayout';
import { formatRupiah } from '@/lib/products';
import { PAYMENT_LABELS } from '@/lib/sales';
import { formatStoreTime } from '@/lib/shifts';
import type { Sale } from '@/types';

interface Props {
    sale: Sale;
    /** Who owes the sale, when it is a bon. */
    customer: string | null;
}

export default function SalesVoidsCreate({ sale, customer }: Props) {
    return (
        <AppLayout title="Batalkan transaksi">
            <PageHeader
                title="Batalkan transaksi"
                description={`${sale.number}, ${formatStoreTime(sale.created_at)}`}
                back={{ href: `/sales/${sale.id}`, label: 'Struk' }}
            />

            <section className="mb-8 max-w-md rounded-xl bg-brick/[0.06] p-5 ring-1 ring-brick/20">
                <p className="text-sm text-ink/60">{customer ? 'Utang yang dihapus' : 'Uang yang dikembalikan'}</p>
                <p className="mt-1 text-4xl font-semibold tracking-tight tabular-nums">{formatRupiah(sale.total)}</p>
                <p className="mt-3 text-sm text-ink/70">
                    {customer
                        ? `Transaksi ini bon atas nama ${customer}, jadi sisa utangnya berkurang.`
                        : `Pembeli membayar lewat ${PAYMENT_LABELS[sale.payment_method]}.`}{' '}
                    Stok kembali setelah dibatalkan, dan pembatalan tidak bisa diurungkan.
                </p>
            </section>

            <Form action={`/sales/${sale.id}/voids`} method="post" className="flex max-w-md flex-col gap-5">
                {({ errors, processing }) => (
                    <>
                        <Field label="Alasan" name="reason" maxLength={255} error={errors.reason} autoFocus required />
                        <SubmitButton processing={processing} busyLabel="Membatalkan..." variant="danger">
                            Batalkan transaksi
                        </SubmitButton>
                    </>
                )}
            </Form>
        </AppLayout>
    );
}
