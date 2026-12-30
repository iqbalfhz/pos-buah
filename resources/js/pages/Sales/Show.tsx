import { Form, Link } from '@inertiajs/react';
import { Plus, Printer, Undo2 } from 'lucide-react';
import { useEffect } from 'react';

import Badge from '@/components/Badge';
import ButtonLink from '@/components/ButtonLink';
import PageHeader from '@/components/PageHeader';
import Receipt, { CancelMark, ReceiptDesk, ReturnMarks } from '@/components/Receipt';
import SubmitButton from '@/components/SubmitButton';
import WhatsAppSend from '@/components/WhatsAppSend';
import AppLayout from '@/layouts/AppLayout';
import { buttonClass } from '@/lib/buttons';
import { paidMessage, showOnCustomerDisplay } from '@/lib/customerDisplay';
import { rememberReceipt } from '@/lib/offlineCashier';
import { usePrintWhenSaved } from '@/lib/print';
import { formatRupiah } from '@/lib/products';
import { CASHIER_SCREEN, PAYMENT_LABELS } from '@/lib/sales';
import { formatStoreTime } from '@/lib/shifts';
import { receiptText } from '@/lib/whatsapp';
import type { BonReceipt, ReturnReceipt, Sale, SaleItem, Settings, Voiding } from '@/types';

/** Refetched with every receipt, then kept for a whole shift in case the connection drops. */
const CASHIER_SCREEN_CACHE: [number, string] = [0, '12h'];

interface Props {
    sale: Sale;
    items: SaleItem[];
    items_total: number;
    cashier: string;
    voiding: Voiding | null;
    /** Oldest first. */
    returns: ReturnReceipt[];
    can_void: boolean;
    can_return: boolean;
    can_review: boolean;
    settings: Settings;
    bon: BonReceipt | null;
}

export default function SalesShow(props: Props) {
    const { sale, items, items_total, cashier, voiding, returns, can_void, can_return, can_review, settings, bon } =
        props;
    const shouldPrint = usePrintWhenSaved();

    useEffect(() => {
        if (shouldPrint) {
            showOnCustomerDisplay(paidMessage(sale));
            void rememberReceipt(sale);
        }
    }, [shouldPrint, sale]);

    return (
        <AppLayout title={`Struk ${sale.number}`}>
            <PageHeader
                title={sale.number}
                description={
                    <span className="flex flex-wrap items-center gap-x-3 gap-y-1">
                        {formatStoreTime(sale.created_at)}, {PAYMENT_LABELS[sale.payment_method]}
                        {bon && ` ${bon.customer}`}, kasir {cashier}
                        {sale.voided_at && <Badge tone="danger">Dibatalkan</Badge>}
                    </span>
                }
                back={{ href: '/sales', label: 'Riwayat' }}
            />

            {can_review && <ReviewNotice sale={sale} />}

            <div className="flex flex-wrap items-start gap-x-12 gap-y-8">
                <ReceiptDesk>
                    <Receipt
                        sale={sale}
                        items={items}
                        itemsTotal={items_total}
                        cashier={cashier}
                        settings={settings}
                        bon={bon}
                        footer={returns.length > 0 && <ReturnMarks total={sale.total} returns={returns} />}
                    >
                        {voiding && sale.voided_at && (
                            <CancelMark at={sale.voided_at} by={voiding.by} reason={voiding.reason} />
                        )}
                    </Receipt>
                </ReceiptDesk>

                <div className="flex w-full max-w-56 flex-col gap-3 print:hidden">
                    <ButtonLink
                        href="/sales/create"
                        prefetch="mount"
                        cacheFor={CASHIER_SCREEN_CACHE}
                        cacheTags={CASHIER_SCREEN}
                        icon={Plus}
                    >
                        Transaksi baru
                    </ButtonLink>
                    <button type="button" onClick={() => window.print()} className={buttonClass('secondary')}>
                        <Printer size={16} aria-hidden />
                        Cetak ulang
                    </button>
                    {!sale.voided_at && (
                        <WhatsAppSend
                            label="WhatsApp pembeli"
                            name="buyer_phone"
                            button="Kirim struk"
                            message={receiptText({ sale, items, itemsTotal: items_total, cashier, settings, bon })}
                            className="mt-3 border-t border-ink/10 pt-5"
                        />
                    )}
                    {can_return && (
                        <ButtonLink href={`/sales/${sale.id}/sale-returns/create`} variant="secondary" icon={Undo2}>
                            Retur barang
                        </ButtonLink>
                    )}
                    {returns.length > 0 && <ReturnSlips returns={returns} />}
                    {can_void && (
                        <Link
                            href={`/sales/${sale.id}/voids/create`}
                            className="mt-3 self-center text-sm font-medium text-brick hover:underline"
                        >
                            Batalkan transaksi
                        </Link>
                    )}
                </div>
            </div>
        </AppLayout>
    );
}

/** Each return's own slip, to print it again. */
function ReturnSlips({ returns }: { returns: ReturnReceipt[] }) {
    return (
        <nav aria-label="Bukti retur" className="mt-3 border-t border-ink/10 pt-5 text-sm">
            <p className="font-medium">Bukti retur</p>
            <ul className="mt-1">
                {returns.map((sale_return) => (
                    <li key={sale_return.id} className="flex justify-between gap-3 py-1 tabular-nums">
                        <Link href={`/sale-returns/${sale_return.id}`} className="text-pine hover:underline">
                            {formatStoreTime(sale_return.created_at)}
                        </Link>
                        <span className="text-ink/60">{formatRupiah(sale_return.refund)}</span>
                    </li>
                ))}
            </ul>
        </nav>
    );
}

function ReviewNotice({ sale }: { sale: Sale }) {
    const isPricedDifferently = sale.recalculated_total !== null && sale.recalculated_total !== sale.total;

    return (
        <section className="mb-8 max-w-xl rounded-xl bg-brick/[0.06] p-5 text-sm ring-1 ring-brick/20 print:hidden">
            <h2 className="font-medium text-brick">Transaksi offline ini perlu dicek</h2>
            {isPricedDifferently ? (
                <>
                    <p className="mt-1 text-ink/70">
                        Kasir memakai harga dan pajak terakhir yang tersimpan di PC. Saat transaksi terkirim, angka di
                        server sudah berbeda.
                    </p>
                    <dl className="mt-3 grid max-w-xs grid-cols-[1fr_auto] gap-y-1 tabular-nums">
                        <dt className="text-ink/60">Total di struk</dt>
                        <dd className="text-right">{formatRupiah(sale.total)}</dd>
                        <dt className="text-ink/60">Hitungan server</dt>
                        <dd className="text-right">{formatRupiah(sale.recalculated_total ?? 0)}</dd>
                    </dl>
                </>
            ) : (
                <p className="mt-1 text-ink/70">
                    Totalnya cocok, tapi jam transaksinya di luar jam shift atau diskonnya lewat batas karyawan. Cek jam
                    di PC kasir dan diskon di struk ini.
                </p>
            )}
            <Form action={`/sales/${sale.id}/reviews`} method="post" className="mt-4">
                {({ processing }) => <SubmitButton processing={processing}>Sudah dicek</SubmitButton>}
            </Form>
        </section>
    );
}
