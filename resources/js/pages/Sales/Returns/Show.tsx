import { Printer } from 'lucide-react';

import ButtonLink from '@/components/ButtonLink';
import PageHeader from '@/components/PageHeader';
import { ReceiptDesk, ReceiptPaper, ReceiptRow, ReceiptTotal } from '@/components/Receipt';
import AppLayout from '@/layouts/AppLayout';
import { buttonClass } from '@/lib/buttons';
import { usePrintWhenSaved } from '@/lib/print';
import { formatQuantity, formatRupiah } from '@/lib/products';
import { PAYMENT_LABELS, refundMethod } from '@/lib/sales';
import { formatStoreTime } from '@/lib/shifts';
import type { ReturnedItem, Sale, SaleReturn, Settings } from '@/types';

interface Props {
    sale: Sale;
    sale_return: SaleReturn;
    items: ReturnedItem[];
    recorded_by: string;
    /** What was left of the sale's total once this return paid back. */
    remaining_total: number;
    /** Who owes the sale, when it is a bon. */
    customer: string | null;
    settings: Settings;
}

export default function SalesReturnsShow(props: Props) {
    const { sale, sale_return, items, recorded_by, remaining_total, customer, settings } = props;
    usePrintWhenSaved();

    return (
        <AppLayout title={`Retur ${sale.number}`}>
            <PageHeader
                title="Bukti retur"
                description={`${sale.number}, diretur ${formatStoreTime(sale_return.created_at)} oleh ${recorded_by}`}
                back={{ href: `/sales/${sale.id}`, label: 'Struk' }}
            />

            <div className="flex flex-wrap items-start gap-x-12 gap-y-8">
                <ReceiptDesk>
                    <ReceiptPaper
                        settings={settings}
                        heading={
                            <>
                                <p className="mt-1 text-[13px] font-semibold">BUKTI RETUR</p>
                                <p className="tabular-nums">Struk {sale.number}</p>
                                <p>{formatStoreTime(sale_return.created_at)}</p>
                                <p>Dicatat: {recorded_by}</p>
                            </>
                        }
                    >
                        <ul className="mt-2 border-y border-dashed border-black/60 py-1.5">
                            {items.map((item, index) => (
                                <li key={index} className="py-0.5">
                                    <p>{item.product_name}</p>
                                    <ReceiptRow label={formatQuantity(item.sell_by, item.quantity)}>
                                        {formatRupiah(item.subtotal)}
                                    </ReceiptRow>
                                </li>
                            ))}
                        </ul>
                        <div className="mt-1.5">
                            <ReceiptTotal label={customer ? 'Utang berkurang' : 'Uang kembali'}>
                                {formatRupiah(sale_return.refund)}
                            </ReceiptTotal>
                            {customer ? (
                                <p className="break-words">Pelanggan: {customer}</p>
                            ) : (
                                <ReceiptRow label="Lewat">{PAYMENT_LABELS[refundMethod(sale)]}</ReceiptRow>
                            )}
                            <ReceiptRow label="Sisa total struk">{formatRupiah(remaining_total)}</ReceiptRow>
                            <p className="mt-1 break-words">Alasan: {sale_return.reason}</p>
                        </div>
                    </ReceiptPaper>
                </ReceiptDesk>

                <div className="flex w-full max-w-56 flex-col gap-3 print:hidden">
                    <button type="button" onClick={() => window.print()} className={buttonClass('primary')}>
                        <Printer size={16} aria-hidden />
                        Cetak ulang
                    </button>
                    <ButtonLink href={`/sales/${sale.id}`} variant="secondary">
                        Lihat struk
                    </ButtonLink>
                    <p className="text-sm text-ink/60">
                        Harga barang tanpa pajak. Uang kembali dihitung dari sisa total yang dihitung ulang.
                    </p>
                </div>
            </div>
        </AppLayout>
    );
}
