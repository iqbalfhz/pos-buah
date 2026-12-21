import { Form, Link } from '@inertiajs/react';

import Field from '@/components/Field';
import LedgerRow from '@/components/LedgerRow';
import PaymentTotals from '@/components/PaymentTotals';
import ShiftTable from '@/components/ShiftTable';
import SubmitButton from '@/components/SubmitButton';
import AppLayout from '@/layouts/AppLayout';
import { formatQuantity, formatRupiah } from '@/lib/products';
import { formatDay, formatDays, PERIOD_LABELS, STOCK_NOTE_LABELS } from '@/lib/reports';
import { formatStoreTime } from '@/lib/shifts';
import type { Earnings, PaymentMethod, Period, Product, Sale, ShiftSummary, StockNote } from '@/types';

const PERIODS: Period[] = ['hari', 'minggu', 'bulan'];

interface Props {
    period: Period;
    date: string;
    days: { first: string; last: string };
    total: Earnings;
    payments: Record<PaymentMethod, number>;
    /** Already taken off the sales. */
    discounts: number;
    /** Keyed by store day, oldest first. */
    earnings: Record<string, Earnings>;
    stock_notes: StockNote[];
    negative_stock: Product[];
    /** Offline sales whose numbers don't match the server's, whatever their date. */
    sales_to_review: Sale[];
    shifts: ShiftSummary[];
}

export default function ReportsStore(props: Props) {
    const { period, date, days, total, payments, discounts, earnings, stock_notes, negative_stock } = props;
    const { sales_to_review, shifts } = props;

    return (
        <AppLayout title="Laporan">
            <h1 className="font-serif text-4xl">Laporan</h1>
            <PeriodPicker period={period} date={date} />
            <Warnings negativeStock={negative_stock} salesToReview={sales_to_review} shifts={shifts} />

            <h2 className="mt-10 font-serif text-2xl">{formatDays(days.first, days.last)}</h2>
            <div className="mt-4 grid gap-x-16 gap-y-8 sm:grid-cols-2">
                <div>
                    <EarningsLedger total={total} />
                    {discounts > 0 && (
                        <p className="mt-3 text-sm text-ink/60">
                            Diskon yang diberikan {formatRupiah(discounts)}, sudah dikurangi dari penjualan.
                        </p>
                    )}
                </div>
                <div>
                    <PaymentTotals payments={payments} />
                    {period === 'hari' && (
                        <Link
                            href={`/sales?date=${date}`}
                            className="mt-6 inline-block text-sm font-medium text-pine hover:underline"
                        >
                            Lihat transaksi tanggal ini
                        </Link>
                    )}
                </div>
            </div>

            {period === 'hari' ? <StockNotes notes={stock_notes} /> : <Days earnings={earnings} />}

            <h2 className="mt-12 font-serif text-2xl">Shift</h2>
            <ShiftTable shifts={shifts} />
        </AppLayout>
    );
}

function PeriodPicker({ period, date }: { period: Period; date: string }) {
    return (
        <div className="mt-6 flex flex-wrap items-end gap-x-8 gap-y-4">
            <nav aria-label="Rentang laporan" className="flex gap-1 rounded-full bg-ink/[0.06] p-1 text-sm">
                {PERIODS.map((option) => (
                    <Link
                        key={option}
                        href={`/reports?period=${option}&date=${date}`}
                        aria-current={option === period ? 'page' : undefined}
                        className={`rounded-full px-4 py-2 font-medium transition-colors ${
                            option === period ? 'bg-ink text-paper' : 'text-ink/70 hover:text-ink'
                        }`}
                    >
                        {PERIOD_LABELS[option]}
                    </Link>
                ))}
            </nav>

            <Form key={date} action="/reports" method="get" className="flex items-end gap-3">
                {({ processing }) => (
                    <>
                        <input type="hidden" name="period" value={period} />
                        <Field label="Tanggal" name="date" type="date" defaultValue={date} required />
                        <SubmitButton processing={processing} busyLabel="Memuat...">
                            Tampilkan
                        </SubmitButton>
                    </>
                )}
            </Form>
        </div>
    );
}

interface WarningsProps {
    negativeStock: Product[];
    salesToReview: Sale[];
    shifts: ShiftSummary[];
}

function Warnings({ negativeStock, salesToReview, shifts }: WarningsProps) {
    const uncounted = shifts.filter((shift) => shift.is_uncounted).length;

    if (negativeStock.length === 0 && salesToReview.length === 0 && uncounted === 0) {
        return null;
    }

    return (
        <ul className="mt-8 flex flex-col gap-2 border-l-2 border-brick pl-4 text-sm text-brick">
            {negativeStock.map((product) => (
                <li key={product.id}>
                    Stok {product.name} minus {formatQuantity(product.sell_by, -product.stock)}. Cek catatan stoknya.
                </li>
            ))}
            {salesToReview.map((sale) => (
                <li key={sale.id}>
                    Transaksi offline{' '}
                    <Link href={`/sales/${sale.id}`} className="font-medium underline">
                        {sale.number}
                    </Link>{' '}
                    perlu dicek.
                </li>
            ))}
            {uncounted > 0 && <li>{uncounted} shift ditutup tanpa menghitung uang laci.</li>}
        </ul>
    );
}

function EarningsLedger({ total }: { total: Earnings }) {
    return (
        <dl className="text-sm tabular-nums">
            <LedgerRow label={`Penjualan, ${total.transactions} transaksi`}>{formatRupiah(total.sales)}</LedgerRow>
            {total.tax > 0 && <LedgerRow label="Pajak untuk disetor">{formatRupiah(-total.tax)}</LedgerRow>}
            <LedgerRow label="Modal buah terjual">{formatRupiah(-total.cost)}</LedgerRow>
            <LedgerRow label="Buah terbuang">{formatRupiah(-total.discarded)}</LedgerRow>
            <div className="mt-2 flex items-baseline justify-between gap-4 border-t border-ink/30 pt-3">
                <dt className="font-medium">Laba</dt>
                <dd className={`font-serif text-3xl ${total.profit < 0 ? 'text-brick' : 'text-pine'}`}>
                    {formatRupiah(total.profit)}
                </dd>
            </div>
        </dl>
    );
}

function Days({ earnings }: { earnings: Record<string, Earnings> }) {
    const days = Object.entries(earnings);

    return (
        <>
            <h2 className="mt-12 font-serif text-2xl">Per hari</h2>
            {days.length === 0 ? (
                <p className="mt-3 text-sm text-ink/60">Belum ada penjualan.</p>
            ) : (
                <div className="mt-3 overflow-x-auto">
                    <table className="w-full text-left text-sm whitespace-nowrap">
                        <thead className="border-b border-ink/15 text-ink/60">
                            <tr>
                                <th className="py-2 pr-4 font-medium">Tanggal</th>
                                <th className="py-2 pr-4 text-right font-medium">Transaksi</th>
                                <th className="py-2 pr-4 text-right font-medium">Penjualan</th>
                                <th className="py-2 pr-4 text-right font-medium">Terbuang</th>
                                <th className="py-2 text-right font-medium">Laba</th>
                            </tr>
                        </thead>
                        <tbody>
                            {days.map(([day, amounts]) => (
                                <tr key={day} className="border-b border-ink/10 tabular-nums">
                                    <td className="py-3 pr-4">
                                        <Link
                                            href={`/reports?period=hari&date=${day}`}
                                            className="font-medium text-pine hover:underline"
                                        >
                                            {formatDay(day)}
                                        </Link>
                                    </td>
                                    <td className="py-3 pr-4 text-right">{amounts.transactions}</td>
                                    <td className="py-3 pr-4 text-right">{formatRupiah(amounts.sales)}</td>
                                    <td className="py-3 pr-4 text-right">{formatRupiah(amounts.discarded)}</td>
                                    <td className={`py-3 text-right ${amounts.profit < 0 ? 'text-brick' : ''}`}>
                                        {formatRupiah(amounts.profit)}
                                    </td>
                                </tr>
                            ))}
                        </tbody>
                    </table>
                </div>
            )}
        </>
    );
}

function StockNotes({ notes }: { notes: StockNote[] }) {
    return (
        <>
            <h2 className="mt-12 font-serif text-2xl">Catatan stok</h2>
            {notes.length === 0 ? (
                <p className="mt-3 text-sm text-ink/60">Tidak ada stok masuk, buah terbuang, atau packing.</p>
            ) : (
                <div className="mt-3 overflow-x-auto">
                    <table className="w-full text-left text-sm whitespace-nowrap">
                        <thead className="border-b border-ink/15 text-ink/60">
                            <tr>
                                <th className="py-2 pr-4 font-medium">Catatan</th>
                                <th className="py-2 pr-4 font-medium">Produk</th>
                                <th className="py-2 pr-4 text-right font-medium">Jumlah</th>
                                <th className="py-2 pr-4 text-right font-medium">Nilai</th>
                                <th className="py-2 pr-4 font-medium">Keterangan</th>
                                <th className="py-2 pr-4 font-medium">Dicatat</th>
                            </tr>
                        </thead>
                        <tbody>
                            {notes.map((note) => (
                                <StockNoteRow key={note.id} note={note} />
                            ))}
                        </tbody>
                    </table>
                </div>
            )}
        </>
    );
}

function StockNoteRow({ note }: { note: StockNote }) {
    return (
        <tr className="border-b border-ink/10 tabular-nums">
            <td className="py-3 pr-4 font-medium">{STOCK_NOTE_LABELS[note.kind]}</td>
            <td className="py-3 pr-4">{note.product_name}</td>
            <td className="py-3 pr-4 text-right">{formatQuantity(note.sell_by, note.quantity)}</td>
            <td className="py-3 pr-4 text-right">{formatRupiah(note.cost)}</td>
            <td className="py-3 pr-4">{note.supplier_name ?? note.note ?? '—'}</td>
            <td className="py-3 pr-4">
                {note.user_name}, {formatStoreTime(note.created_at)}
            </td>
        </tr>
    );
}
