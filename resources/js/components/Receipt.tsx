import type { ReactNode } from 'react';

import { formatQuantity, formatRupiah } from '@/lib/products';
import {
    amountBeforeDiscount,
    cartDiscountOf,
    formatItemPrice,
    formatRounding,
    isSplit,
    PAYMENT_LABELS,
    paymentParts,
    roundingOf,
} from '@/lib/sales';
import { formatStoreTime } from '@/lib/shifts';
import type { BonReceipt, ReceiptSale, ReturnReceipt, SaleItem, Settings } from '@/types';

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
    /** Printed under the payment, like what came back since. */
    footer?: ReactNode;
}

export default function Receipt({ sale, items, itemsTotal, cashier, settings, bon, children, footer }: Props) {
    return (
        <ReceiptPaper
            settings={settings}
            heading={
                <>
                    <p className="tabular-nums">{sale.number}</p>
                    <p>{formatStoreTime(sale.created_at)}</p>
                    <p>Kasir: {cashier}</p>
                </>
            }
        >
            {children}

            <ReceiptItems items={items} />

            <div className="mt-1.5">
                <ReceiptBill bill={sale} itemsTotal={itemsTotal} cartDiscount={cartDiscountOf(items)} />
                <ReceiptPayment sale={sale} bon={bon} />
            </div>

            {footer}
        </ReceiptPaper>
    );
}

export function ReceiptItems({ items }: { items: SaleItem[] }) {
    return (
        <ul className="mt-2 border-y border-dashed border-black/60 py-1.5">
            {items.map((item) => (
                <li key={item.id} className="py-0.5">
                    <p>{item.product_name}</p>
                    <ReceiptRow label={formatItemPrice(item)}>{formatRupiah(amountBeforeDiscount(item))}</ReceiptRow>
                    {item.discount > 0 && <ReceiptRow label="Diskon">{formatRupiah(-item.discount)}</ReceiptRow>}
                </li>
            ))}
        </ul>
    );
}

interface BillProps {
    bill: Pick<ReceiptSale, 'tax_percent' | 'tax' | 'total' | 'shipping_fee'>;
    /** After the potongan. */
    itemsTotal: number;
    cartDiscount?: number;
}

/** The items' total, the potongan, its tax, the Rp500 rounding, a delivery's ongkir, and what that comes to. */
export function ReceiptBill({ bill, itemsTotal, cartDiscount = 0 }: BillProps) {
    return (
        <>
            <ReceiptRow label="Jumlah">{formatRupiah(itemsTotal + cartDiscount)}</ReceiptRow>
            {cartDiscount > 0 && <ReceiptRow label="Potongan">{formatRupiah(-cartDiscount)}</ReceiptRow>}
            {bill.tax > 0 && <ReceiptRow label={`Pajak ${bill.tax_percent}%`}>{formatRupiah(bill.tax)}</ReceiptRow>}
            <ReceiptRow label="Pembulatan">{formatRounding(roundingOf(bill, itemsTotal))}</ReceiptRow>
            {(bill.shipping_fee ?? 0) > 0 && (
                <ReceiptRow label="Ongkir">{formatRupiah(bill.shipping_fee ?? 0)}</ReceiptRow>
            )}
            <ReceiptTotal label="Total">{formatRupiah(bill.total)}</ReceiptTotal>
        </>
    );
}

/**
 * A pickup takes the order's deposit off first. One the deposit paid in full has nothing left to pay. A
 * split payment lists its cash and the rest, and gives no change.
 */
function ReceiptPayment({ sale, bon }: { sale: ReceiptSale; bon?: BonReceipt | null }) {
    const deposit = sale.deposit ?? 0;
    const depositRow = deposit > 0 && <ReceiptRow label="DP pesanan">{formatRupiah(-deposit)}</ReceiptRow>;
    if (deposit > 0 && deposit === sale.total) {
        return depositRow;
    }

    return (
        <>
            {depositRow}
            {paymentParts(sale).map((part) => (
                <ReceiptRow key={part.method} label={PAYMENT_LABELS[part.method]}>
                    {formatRupiah(part.amount)}
                </ReceiptRow>
            ))}
            {bon && (
                <>
                    <p className="break-words">Pelanggan: {bon.customer}</p>
                    <ReceiptRow label="Sisa utang">{formatRupiah(bon.debt)}</ReceiptRow>
                </>
            )}
            {!bon && !isSplit(sale) && <ReceiptRow label="Kembalian">{formatRupiah(sale.change_amount)}</ReceiptRow>}
        </>
    );
}

/** A desk under the receipt on screen, so the white paper stands out. */
export function ReceiptDesk({ children }: { children: ReactNode }) {
    return <div className="rounded-xl bg-ink/[0.05] p-6 sm:p-8 print:bg-transparent print:p-0">{children}</div>;
}

interface PaperProps {
    settings: Settings;
    /** Under the store's name and address, like the receipt number and time. */
    heading: ReactNode;
    children: ReactNode;
}

/** A receipt as wide as the printer's paper, with the store at the top and its closing line at the bottom. */
export function ReceiptPaper({ settings, heading, children }: PaperProps) {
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
                <div className="mt-1">{heading}</div>
            </header>

            {children}

            {settings.receipt_footer && (
                <p className="mt-3 border-t border-dashed border-black/60 pt-2 text-center text-balance break-words whitespace-pre-line">
                    {settings.receipt_footer}
                </p>
            )}
        </article>
    );
}

export function ReceiptRow({ label, children }: { label: string; children: ReactNode }) {
    return (
        <p className="flex justify-between gap-2 tabular-nums">
            <span>{label}</span>
            <span className="shrink-0">{children}</span>
        </p>
    );
}

/** The amount the receipt is about, printed bigger. */
export function ReceiptTotal({ label, children }: { label: string; children: ReactNode }) {
    return (
        <p className="my-1 flex justify-between text-[13px] font-semibold tabular-nums">
            <span>{label}</span>
            <span>{children}</span>
        </p>
    );
}

/** What came back of a sale, each return with what it paid back, and the total left after them. */
export function ReturnMarks({ total, returns }: { total: number; returns: ReturnReceipt[] }) {
    const refunded = returns.reduce((sum, sale_return) => sum + sale_return.refund, 0);

    return (
        <div className="mt-2 border-t border-dashed border-black/60 pt-1.5">
            <p className="text-center text-[13px] font-semibold">RETUR</p>
            {returns.map((sale_return) => (
                <div key={sale_return.id} className="py-0.5">
                    <p>{formatStoreTime(sale_return.created_at)}</p>
                    {sale_return.items.map((item, index) => (
                        <p key={index} className="break-words">
                            {item.product_name} {formatQuantity(item.sell_by, item.quantity)}
                        </p>
                    ))}
                    <ReceiptRow label="Dikembalikan">{formatRupiah(-sale_return.refund)}</ReceiptRow>
                </div>
            ))}
            <ReceiptTotal label="Sisa total">{formatRupiah(total - refunded)}</ReceiptTotal>
        </div>
    );
}

/** Stamped on a receipt that was cancelled, with when, by whom, and why. */
export function CancelMark({ at, by, reason }: { at: string; by: string; reason: string | null }) {
    return (
        <div className="mt-2 border border-black p-1.5 text-center">
            <p className="text-[13px] font-semibold">DIBATALKAN</p>
            <p>
                {formatStoreTime(at)} oleh {by}
            </p>
            {reason && <p className="break-words">Alasan: {reason}</p>}
        </div>
    );
}
