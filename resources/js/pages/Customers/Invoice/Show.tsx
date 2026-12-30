import { Printer } from 'lucide-react';

import PageHeader from '@/components/PageHeader';
import AppLayout from '@/layouts/AppLayout';
import { buttonClass } from '@/lib/buttons';
import { formatRupiah } from '@/lib/products';
import { formatItemPrice } from '@/lib/sales';
import { formatStoreDay } from '@/lib/shifts';
import type { Customer, InvoiceBon, Settings } from '@/types';

interface Props {
    customer: Customer;
    /** Oldest first. Payments pay off the oldest bon first. */
    bon: InvoiceBon[];
    debt: number;
    printed_at: string;
    settings: Settings;
}

/** The unpaid bon of one customer on A4, to hand over on paper or save as a PDF from the print dialog. */
export default function CustomerInvoiceShow({ customer, bon, debt, printed_at, settings }: Props) {
    return (
        <AppLayout title={`Faktur ${customer.name}`}>
            <PageHeader
                title="Faktur bon"
                description={`${customer.name}, ${bon.length} bon belum lunas`}
                back={{ href: `/customers/${customer.id}`, label: customer.name }}
                actions={
                    bon.length > 0 && (
                        <button type="button" onClick={() => window.print()} className={buttonClass('secondary')}>
                            <Printer size={16} aria-hidden />
                            Cetak faktur
                        </button>
                    )
                }
            />

            {bon.length === 0 ? (
                <p className="text-ink/60">{customer.name} sedang tidak punya bon yang belum lunas.</p>
            ) : (
                <article className="max-w-3xl bg-white px-6 py-8 text-ink ring-1 ring-ink/10 [page:report] sm:px-10 print:max-w-none print:p-0 print:ring-0">
                    <header className="flex flex-wrap items-start justify-between gap-x-8 gap-y-3 border-b border-ink/30 pb-4">
                        <div className="min-w-0">
                            <p className="font-serif text-3xl">{settings.business_name}</p>
                            <StoreContact settings={settings} />
                        </div>
                        <div className="text-sm sm:text-right">
                            <p className="font-medium tracking-wide uppercase">Faktur bon</p>
                            <p className="text-ink/60">Dicetak {formatStoreDay(printed_at)}</p>
                        </div>
                    </header>

                    <p className="mt-6 text-sm text-ink/60">Untuk</p>
                    <p className="font-serif text-2xl break-words">{customer.name}</p>

                    <div className="mt-6 flex flex-col gap-6">
                        {bon.map((sale) => (
                            <BonEntry key={sale.id} sale={sale} />
                        ))}
                    </div>

                    <footer className="mt-8 flex items-baseline justify-between gap-6 border-t-2 border-ink pt-3">
                        <p className="font-medium">Total sisa utang</p>
                        <p className="font-serif text-3xl tabular-nums">{formatRupiah(debt)}</p>
                    </footer>
                </article>
            )}
        </AppLayout>
    );
}

function StoreContact({ settings }: { settings: Settings }) {
    return (
        <>
            {settings.address && <p className="mt-1 text-sm whitespace-pre-line text-ink/70">{settings.address}</p>}
            {settings.phone && <p className="text-sm text-ink/70">Telp/WA {settings.phone}</p>}
        </>
    );
}

/** One bon item by item, then what returns and payments took off it, down to what is left. */
function BonEntry({ sale }: { sale: InvoiceBon }) {
    return (
        <section className="break-inside-avoid">
            <h2 className="flex flex-wrap justify-between gap-x-4 border-b border-ink/15 pb-1 text-sm">
                <span className="font-medium">{formatStoreDay(sale.created_at)}</span>
                <span className="text-ink/60 tabular-nums">Struk {sale.number}</span>
            </h2>
            <table className="mt-1 w-full text-sm tabular-nums">
                <tbody>
                    {sale.items.map((item) => (
                        <tr key={item.id} className="align-top">
                            <td className="py-1 pr-3 break-words">
                                {item.product_name}
                                <span className="block text-ink/60">
                                    {formatItemPrice(item)}
                                    {item.discount > 0 && `, diskon ${formatRupiah(item.discount)}`}
                                </span>
                            </td>
                            <td className="py-1 text-right whitespace-nowrap">{formatRupiah(item.subtotal)}</td>
                        </tr>
                    ))}
                </tbody>
            </table>
            <dl className="mt-1 ml-auto grid max-w-64 grid-cols-[1fr_auto] gap-x-6 text-sm tabular-nums">
                <dt className="text-ink/60">Total</dt>
                <dd className="text-right">{formatRupiah(sale.total)}</dd>
                {sale.returned > 0 && (
                    <>
                        <dt className="text-ink/60">Retur</dt>
                        <dd className="text-right">{formatRupiah(-sale.returned)}</dd>
                    </>
                )}
                {sale.paid > 0 && (
                    <>
                        <dt className="text-ink/60">Sudah dibayar</dt>
                        <dd className="text-right">{formatRupiah(-sale.paid)}</dd>
                    </>
                )}
                <dt className="font-medium">Sisa</dt>
                <dd className="text-right font-medium">{formatRupiah(sale.remaining)}</dd>
            </dl>
        </section>
    );
}
