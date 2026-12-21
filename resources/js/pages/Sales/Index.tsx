import { Form, Link } from '@inertiajs/react';

import Field from '@/components/Field';
import SubmitButton from '@/components/SubmitButton';
import AppLayout from '@/layouts/AppLayout';
import { formatRupiah } from '@/lib/products';
import { PAYMENT_LABELS } from '@/lib/sales';
import { formatStoreTime } from '@/lib/shifts';
import type { Sale } from '@/types';

interface Props {
    sales: Sale[];
    /** The store day shown to pemilik. Karyawan always see their open shift. */
    date: string | null;
}

export default function SalesIndex({ sales, date }: Props) {
    return (
        <AppLayout title="Riwayat">
            <h1 className="font-serif text-4xl">Riwayat transaksi</h1>

            {date === null ? (
                <p className="mt-3 text-ink/70">Transaksi selama shift ini.</p>
            ) : (
                <Form action="/sales" method="get" className="mt-6 flex items-end gap-3">
                    {({ processing }) => (
                        <>
                            <Field label="Tanggal" name="date" type="date" defaultValue={date} required />
                            <SubmitButton processing={processing} busyLabel="Memuat...">
                                Tampilkan
                            </SubmitButton>
                        </>
                    )}
                </Form>
            )}

            {sales.length === 0 ? (
                <p className="mt-10 text-ink/60">Belum ada transaksi.</p>
            ) : (
                <table className="mt-8 w-full text-left text-sm">
                    <thead className="border-b border-ink/15 text-ink/60">
                        <tr>
                            <th className="py-2 pr-4 font-medium">Nomor struk</th>
                            <th className="py-2 pr-4 font-medium">Waktu</th>
                            <th className="py-2 pr-4 font-medium">Bayar</th>
                            <th className="py-2 pr-4 text-right font-medium">Total</th>
                            <th className="py-2" />
                        </tr>
                    </thead>
                    <tbody>
                        {sales.map((sale) => (
                            <SaleRow key={sale.id} sale={sale} />
                        ))}
                    </tbody>
                </table>
            )}
        </AppLayout>
    );
}

function SaleRow({ sale }: { sale: Sale }) {
    const isVoided = sale.voided_at !== null;

    return (
        <tr className={`border-b border-ink/10 tabular-nums ${isVoided ? 'text-ink/45' : ''}`}>
            <td className="py-3 pr-4">
                <span className="font-medium">{sale.number}</span>
                {isVoided && (
                    <span className="ml-2 rounded-full bg-brick/10 px-2 py-0.5 text-xs text-brick">Dibatalkan</span>
                )}
            </td>
            <td className="py-3 pr-4">{formatStoreTime(sale.created_at)}</td>
            <td className="py-3 pr-4">{PAYMENT_LABELS[sale.payment_method]}</td>
            <td className={`py-3 pr-4 text-right ${isVoided ? 'line-through' : ''}`}>{formatRupiah(sale.total)}</td>
            <td className="py-3 text-right">
                <Link href={`/sales/${sale.id}`} className="font-medium text-pine hover:underline">
                    Struk
                </Link>
            </td>
        </tr>
    );
}
