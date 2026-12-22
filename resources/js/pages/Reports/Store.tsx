import { Link } from '@inertiajs/react';

import DataTable from '@/components/DataTable';
import DateFilter from '@/components/DateFilter';
import EmptyState from '@/components/EmptyState';
import { Figure, FigureRow } from '@/components/Figures';
import LedgerRow from '@/components/LedgerRow';
import PageHeader from '@/components/PageHeader';
import Panel from '@/components/Panel';
import PaymentTotals from '@/components/PaymentTotals';
import Section from '@/components/Section';
import ShiftTable from '@/components/ShiftTable';
import TextLink from '@/components/TextLink';
import ToCheck from '@/components/ToCheck';
import AppLayout from '@/layouts/AppLayout';
import { formatQuantity, formatRupiah } from '@/lib/products';
import { formatDay, formatDays, PERIOD_LABELS, STOCK_NOTE_LABELS } from '@/lib/reports';
import { formatStoreTime } from '@/lib/shifts';
import type { Earnings, Payments, Period, Product, Sale, ShiftSummary, StockNote } from '@/types';

const PERIODS: Period[] = ['hari', 'minggu', 'bulan'];

interface Props {
    period: Period;
    date: string;
    days: { first: string; last: string };
    total: Earnings;
    payments: Payments;
    /** Already taken off the sales. */
    discounts: number;
    /** Keyed by store day, oldest first. */
    earnings: Record<string, Earnings>;
    stock_notes: StockNote[];
    negative_stock: Product[];
    /** Offline sales whose numbers don't match the server's, whatever their date. */
    sales_to_review: Sale[];
    /** Offline shifts that wait for pemilik before they're paid, whatever their date. */
    shifts_to_review: ShiftSummary[];
    shifts: ShiftSummary[];
}

export default function ReportsStore(props: Props) {
    const { period, date, days, total, payments, discounts, earnings, stock_notes, negative_stock } = props;
    const { sales_to_review, shifts_to_review, shifts } = props;
    const range = formatDays(days.first, days.last);

    return (
        <AppLayout title="Laporan" wide>
            <PageHeader title="Laporan" description={range} actions={<PeriodPicker period={period} date={date} />} />

            <FigureRow label={range}>
                <Figure label="Penjualan" value={formatRupiah(total.sales)} isHero />
                <Figure label="Transaksi" value={String(total.transactions)} />
                <Figure label="Laba" value={formatRupiah(total.profit)} isLoss={total.profit < 0} />
                <Figure label="Uang masuk">
                    <div className="mt-1">
                        <PaymentTotals payments={payments} />
                    </div>
                </Figure>
            </FigureRow>

            <div className="mt-8 grid items-start gap-6 xl:grid-cols-[minmax(0,1fr)_22rem]">
                <Panel
                    title="Rincian laba"
                    action={
                        period === 'hari' && (
                            <TextLink href={`/sales?date=${date}`} icon>
                                Transaksi tanggal ini
                            </TextLink>
                        )
                    }
                >
                    <div className="mt-4">
                        <EarningsLedger total={total} />
                    </div>
                    {discounts > 0 && (
                        <p className="mt-4 text-sm text-ink/60">
                            Diskon yang diberikan {formatRupiah(discounts)}, sudah dikurangi dari penjualan.
                        </p>
                    )}
                </Panel>
                <ToCheck
                    negativeStock={negative_stock}
                    salesToReview={sales_to_review}
                    uncountedShifts={shifts.filter((shift) => shift.is_uncounted)}
                    shiftsToReview={shifts_to_review}
                />
            </div>

            {period === 'hari' ? <StockNotes notes={stock_notes} /> : <Days earnings={earnings} />}

            <Section title="Shift">
                <ShiftTable shifts={shifts} />
            </Section>
        </AppLayout>
    );
}

function PeriodPicker({ period, date }: { period: Period; date: string }) {
    return (
        <>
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
            <DateFilter action="/reports" label="Tanggal" name="date" value={date} button="Tampilkan">
                <input type="hidden" name="period" value={period} />
            </DateFilter>
        </>
    );
}

function EarningsLedger({ total }: { total: Earnings }) {
    return (
        <dl className="text-sm tabular-nums">
            <LedgerRow label={`Penjualan, ${total.transactions} transaksi`}>{formatRupiah(total.sales)}</LedgerRow>
            {total.tax > 0 && <LedgerRow label="Pajak untuk disetor">{formatRupiah(-total.tax)}</LedgerRow>}
            <LedgerRow label="Modal buah terjual">{formatRupiah(-total.cost)}</LedgerRow>
            <LedgerRow label="Buah terbuang">{formatRupiah(-total.discarded)}</LedgerRow>
            {total.stock_difference !== 0 && (
                <LedgerRow label="Selisih stok opname">{formatRupiah(total.stock_difference)}</LedgerRow>
            )}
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
    // Shown only for a range that had a stock count, to keep the table narrow on a phone.
    const hasStockCount = days.some(([, amounts]) => amounts.stock_difference !== 0);

    return (
        <Section title="Per hari">
            {days.length === 0 ? (
                <EmptyState>Belum ada penjualan.</EmptyState>
            ) : (
                <DataTable>
                    <thead>
                        <tr>
                            <th>Tanggal</th>
                            <th className="text-right">Transaksi</th>
                            <th className="text-right">Penjualan</th>
                            <th className="text-right">Terbuang</th>
                            {hasStockCount && <th className="text-right">Selisih stok</th>}
                            <th className="text-right">Laba</th>
                        </tr>
                    </thead>
                    <tbody>
                        {days.map(([day, amounts]) => (
                            <tr key={day}>
                                <td>
                                    <Link
                                        href={`/reports?period=hari&date=${day}`}
                                        className="font-medium text-pine hover:underline"
                                    >
                                        {formatDay(day)}
                                    </Link>
                                </td>
                                <td className="text-right">{amounts.transactions}</td>
                                <td className="text-right">{formatRupiah(amounts.sales)}</td>
                                <td className="text-right">{formatRupiah(amounts.discarded)}</td>
                                {hasStockCount && (
                                    <td className="text-right">{formatRupiah(amounts.stock_difference)}</td>
                                )}
                                <td className={`text-right ${amounts.profit < 0 ? 'text-brick' : ''}`}>
                                    {formatRupiah(amounts.profit)}
                                </td>
                            </tr>
                        ))}
                    </tbody>
                </DataTable>
            )}
        </Section>
    );
}

function StockNotes({ notes }: { notes: StockNote[] }) {
    return (
        <Section title="Catatan stok">
            {notes.length === 0 ? (
                <EmptyState>Tidak ada stok masuk, buah terbuang, packing, atau stok opname.</EmptyState>
            ) : (
                <DataTable>
                    <thead>
                        <tr>
                            <th>Catatan</th>
                            <th>Produk</th>
                            <th className="text-right">Jumlah</th>
                            <th className="text-right">Nilai</th>
                            <th>Keterangan</th>
                            <th>Dicatat</th>
                        </tr>
                    </thead>
                    <tbody>
                        {notes.map((note) => (
                            <tr key={note.id}>
                                <td className="font-medium">{STOCK_NOTE_LABELS[note.kind]}</td>
                                <td>{note.product_name}</td>
                                <td className="text-right">{formatQuantity(note.sell_by, note.quantity)}</td>
                                <td className="text-right">{formatRupiah(note.cost)}</td>
                                <td>{note.supplier_name ?? note.note ?? '—'}</td>
                                <td>
                                    {note.user_name}, {formatStoreTime(note.created_at)}
                                </td>
                            </tr>
                        ))}
                    </tbody>
                </DataTable>
            )}
        </Section>
    );
}
