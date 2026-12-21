import { Link, usePage } from '@inertiajs/react';
import { type ReactNode, useEffect } from 'react';

import AppLayout from '@/layouts/AppLayout';
import { formatQuantity, formatRupiah } from '@/lib/products';
import { formatRounding, PAYMENT_LABELS } from '@/lib/sales';
import { formatStoreTime } from '@/lib/shifts';
import type { PaperWidth, Sale, SaleItem, SharedProps, Voiding } from '@/types';

interface Props {
    sale: Sale;
    items: SaleItem[];
    items_total: number;
    cashier: string;
    voiding: Voiding | null;
    can_void: boolean;
    paper_width: PaperWidth;
}

export default function SalesShow({ sale, items, items_total, cashier, voiding, can_void, paper_width }: Props) {
    const { props, flash } = usePage<SharedProps>();
    const shouldPrint = flash.print === true;

    useEffect(() => {
        if (shouldPrint) {
            window.print();
        }
    }, [shouldPrint]);

    return (
        <AppLayout title={`Struk ${sale.number}`}>
            <div className="flex flex-wrap items-start gap-10">
                <article
                    style={{ width: `${paper_width}mm` }}
                    className="bg-white px-[3mm] py-[4mm] text-[11px] leading-snug text-black shadow-sm ring-1 ring-ink/10 print:shadow-none print:ring-0"
                >
                    <header className="text-center">
                        <p className="font-serif text-base">{props.name}</p>
                        <p className="mt-1 tabular-nums">{sale.number}</p>
                        <p>{formatStoreTime(sale.created_at)}</p>
                        <p>Kasir: {cashier}</p>
                    </header>

                    {voiding && sale.voided_at && <VoidMark voiding={voiding} voidedAt={sale.voided_at} />}

                    <ul className="mt-2 border-y border-dashed border-black/60 py-1.5">
                        {items.map((item) => (
                            <li key={item.id} className="py-0.5">
                                <p>{item.product_name}</p>
                                <ReceiptRow
                                    label={`${formatQuantity(item.sell_by, item.quantity)} × ${formatRupiah(item.price)}`}
                                >
                                    {formatRupiah(item.subtotal)}
                                </ReceiptRow>
                            </li>
                        ))}
                    </ul>

                    <div className="mt-1.5">
                        <ReceiptRow label="Jumlah">{formatRupiah(items_total)}</ReceiptRow>
                        <ReceiptRow label="Pembulatan">{formatRounding(sale.total - items_total)}</ReceiptRow>
                        <p className="my-1 flex justify-between text-[13px] font-semibold tabular-nums">
                            <span>Total</span>
                            <span>{formatRupiah(sale.total)}</span>
                        </p>
                        <ReceiptRow label={PAYMENT_LABELS[sale.payment_method]}>
                            {formatRupiah(sale.paid_amount)}
                        </ReceiptRow>
                        <ReceiptRow label="Kembalian">{formatRupiah(sale.change_amount)}</ReceiptRow>
                    </div>

                    <p className="mt-3 border-t border-dashed border-black/60 pt-2 text-center">Terima kasih</p>
                </article>

                <div className="flex flex-col items-start gap-3 print:hidden">
                    <Link
                        href="/sales/create"
                        className="rounded-full bg-pine px-6 py-3 font-medium text-paper transition-colors hover:bg-pine/90"
                    >
                        Transaksi baru
                    </Link>
                    <button
                        type="button"
                        onClick={() => window.print()}
                        className="rounded-full px-6 py-3 font-medium text-pine hover:bg-pine/10"
                    >
                        Cetak ulang
                    </button>
                    {can_void && (
                        <Link
                            href={`/sales/${sale.id}/voids/create`}
                            className="rounded-full px-6 py-3 font-medium text-brick hover:bg-brick/10"
                        >
                            Batalkan transaksi
                        </Link>
                    )}
                </div>
            </div>
        </AppLayout>
    );
}

function VoidMark({ voiding, voidedAt }: { voiding: Voiding; voidedAt: string }) {
    return (
        <div className="mt-2 border border-black p-1.5 text-center">
            <p className="text-[13px] font-semibold">DIBATALKAN</p>
            <p>
                {formatStoreTime(voidedAt)} oleh {voiding.by}
            </p>
            <p className="break-words">Alasan: {voiding.reason}</p>
        </div>
    );
}

function ReceiptRow({ label, children }: { label: string; children: ReactNode }) {
    return (
        <p className="flex justify-between gap-2 tabular-nums">
            <span>{label}</span>
            <span className="shrink-0">{children}</span>
        </p>
    );
}
