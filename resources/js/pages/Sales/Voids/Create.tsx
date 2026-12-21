import { Form, Link } from '@inertiajs/react';

import Field from '@/components/Field';
import SubmitButton from '@/components/SubmitButton';
import AppLayout from '@/layouts/AppLayout';
import { formatRupiah } from '@/lib/products';
import { PAYMENT_LABELS } from '@/lib/sales';
import { formatStoreTime } from '@/lib/shifts';
import type { Sale } from '@/types';

export default function SalesVoidsCreate({ sale }: { sale: Sale }) {
    return (
        <AppLayout title="Batalkan transaksi">
            <h1 className="font-serif text-4xl">Batalkan transaksi</h1>
            <p className="mt-3 text-ink/70 tabular-nums">
                {sale.number}, {formatStoreTime(sale.created_at)}
            </p>

            <p className="mt-8 font-serif text-3xl tabular-nums">Kembalikan {formatRupiah(sale.total)}</p>
            <p className="mt-2 max-w-md text-sm text-ink/60">
                Pembeli membayar lewat {PAYMENT_LABELS[sale.payment_method]}. Stok kembali setelah dibatalkan, dan
                pembatalan tidak bisa diurungkan.
            </p>

            <Form action={`/sales/${sale.id}/voids`} method="post" className="mt-8 flex max-w-md flex-col gap-5">
                {({ errors, processing }) => (
                    <>
                        <Field label="Alasan" name="reason" maxLength={255} error={errors.reason} autoFocus required />
                        <SubmitButton processing={processing} busyLabel="Membatalkan...">
                            Batalkan transaksi
                        </SubmitButton>
                        <Link
                            href={`/sales/${sale.id}`}
                            className="self-center text-sm font-medium text-pine hover:underline"
                        >
                            Kembali ke struk
                        </Link>
                    </>
                )}
            </Form>
        </AppLayout>
    );
}
