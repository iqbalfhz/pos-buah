import { usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import { formatQuantity, formatRupiah } from '@/lib/products';
import { formatRounding, PAYMENT_LABELS } from '@/lib/sales';
import { formatStoreTime } from '@/lib/shifts';
import type { PaperWidth, ReceiptSale, SaleItem, SharedProps } from '@/types';

interface Props {
    sale: ReceiptSale;
    items: SaleItem[];
    itemsTotal: number;
    cashier: string;
    paperWidth: PaperWidth;
    /** Printed between the header and the items, like the void mark. */
    children?: ReactNode;
}

export default function Receipt({ sale, items, itemsTotal, cashier, paperWidth, children }: Props) {
    const { name } = usePage<SharedProps>().props;

    return (
        <article
            style={{ width: `${paperWidth}mm` }}
            className="bg-white px-[3mm] py-[4mm] text-[11px] leading-snug text-black shadow-sm ring-1 ring-ink/10 print:shadow-none print:ring-0"
        >
            <header className="text-center">
                <p className="font-serif text-base">{name}</p>
                <p className="mt-1 tabular-nums">{sale.number}</p>
                <p>{formatStoreTime(sale.created_at)}</p>
                <p>Kasir: {cashier}</p>
            </header>

            {children}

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
                <ReceiptRow label="Jumlah">{formatRupiah(itemsTotal)}</ReceiptRow>
                <ReceiptRow label="Pembulatan">{formatRounding(sale.total - itemsTotal)}</ReceiptRow>
                <p className="my-1 flex justify-between text-[13px] font-semibold tabular-nums">
                    <span>Total</span>
                    <span>{formatRupiah(sale.total)}</span>
                </p>
                <ReceiptRow label={PAYMENT_LABELS[sale.payment_method]}>{formatRupiah(sale.paid_amount)}</ReceiptRow>
                <ReceiptRow label="Kembalian">{formatRupiah(sale.change_amount)}</ReceiptRow>
            </div>

            <p className="mt-3 border-t border-dashed border-black/60 pt-2 text-center">Terima kasih</p>
        </article>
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
