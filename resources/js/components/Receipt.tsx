import type { ReactNode } from 'react';

import { formatRupiah } from '@/lib/products';
import { amountBeforeDiscount, formatItemPrice, formatRounding, PAYMENT_LABELS, roundingOf } from '@/lib/sales';
import { formatStoreTime } from '@/lib/shifts';
import type { BonReceipt, ReceiptSale, SaleItem, Settings } from '@/types';

interface Props {
    sale: ReceiptSale;
    items: SaleItem[];
    itemsTotal: number;
    cashier: string;
    settings: Settings;
    /** Who owes a bon sale, printed instead of the change. */
    bon?: BonReceipt | null;
    /** Printed between the header and the items, like the void mark. */
    children?: ReactNode;
}

export default function Receipt({ sale, items, itemsTotal, cashier, settings, bon, children }: Props) {
    return (
        <article
            style={{ width: `${settings.receipt_paper_width}mm` }}
            className="bg-white px-[3mm] py-[4mm] text-[11px] leading-snug text-black shadow-sm ring-1 ring-ink/10 print:shadow-none print:ring-0"
        >
            <header className="text-center break-words">
                <p className="font-serif text-base">{settings.business_name}</p>
                {settings.address && <p className="whitespace-pre-line">{settings.address}</p>}
                {settings.phone && <p>Telp/WA {settings.phone}</p>}
                {settings.social_media && <p>{settings.social_media}</p>}
                <p className="mt-1 tabular-nums">{sale.number}</p>
                <p>{formatStoreTime(sale.created_at)}</p>
                <p>Kasir: {cashier}</p>
            </header>

            {children}

            <ul className="mt-2 border-y border-dashed border-black/60 py-1.5">
                {items.map((item) => (
                    <li key={item.id} className="py-0.5">
                        <p>{item.product_name}</p>
                        <ReceiptRow label={formatItemPrice(item)}>
                            {formatRupiah(amountBeforeDiscount(item))}
                        </ReceiptRow>
                        {item.discount > 0 && <ReceiptRow label="Diskon">{formatRupiah(-item.discount)}</ReceiptRow>}
                    </li>
                ))}
            </ul>

            <div className="mt-1.5">
                <ReceiptRow label="Jumlah">{formatRupiah(itemsTotal)}</ReceiptRow>
                {sale.tax > 0 && <ReceiptRow label={`Pajak ${sale.tax_percent}%`}>{formatRupiah(sale.tax)}</ReceiptRow>}
                <ReceiptRow label="Pembulatan">{formatRounding(roundingOf(sale, itemsTotal))}</ReceiptRow>
                <p className="my-1 flex justify-between text-[13px] font-semibold tabular-nums">
                    <span>Total</span>
                    <span>{formatRupiah(sale.total)}</span>
                </p>
                <ReceiptRow label={PAYMENT_LABELS[sale.payment_method]}>{formatRupiah(sale.paid_amount)}</ReceiptRow>
                {bon ? (
                    <>
                        <p className="break-words">Pelanggan: {bon.customer}</p>
                        <ReceiptRow label="Sisa utang">{formatRupiah(bon.debt)}</ReceiptRow>
                    </>
                ) : (
                    <ReceiptRow label="Kembalian">{formatRupiah(sale.change_amount)}</ReceiptRow>
                )}
            </div>

            {settings.receipt_footer && (
                <p className="mt-3 border-t border-dashed border-black/60 pt-2 text-center text-balance break-words whitespace-pre-line">
                    {settings.receipt_footer}
                </p>
            )}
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
