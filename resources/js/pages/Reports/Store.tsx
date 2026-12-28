import { Link } from '@inertiajs/react';

import CashOutTable from '@/components/CashOutTable';
import DataTable from '@/components/DataTable';
import EmptyState from '@/components/EmptyState';
import { Figure, FigureRow } from '@/components/Figures';
import HourlyChart from '@/components/HourlyChart';
import LedgerRow from '@/components/LedgerRow';
import PageHeader from '@/components/PageHeader';
import Panel from '@/components/Panel';
import PeriodPicker from '@/components/PeriodPicker';
import PaymentTotals from '@/components/PaymentTotals';
import Section from '@/components/Section';
import ShiftTable from '@/components/ShiftTable';
import TextLink from '@/components/TextLink';
import ToCheck from '@/components/ToCheck';
import AppLayout from '@/layouts/AppLayout';
import { formatQuantity, formatRupiah } from '@/lib/products';
import { describeNote, formatDay, formatDays, MOVEMENT_LABELS, productQuantities, roundingOf } from '@/lib/reports';
import { formatStoreTime } from '@/lib/shifts';
import type {
    AgingProduct,
    CashOutEntry,
    CustomerWithDebt,
    Earnings,
    HourlySales,
    NetProfit,
    Order,
    Payments,
    Period,
    Product,
    ProductEarnings,
    ProductStock,
    Sale,
    ShiftSummary,
    StockNote,
} from '@/types';

const WIDE_ONLY = 'hidden sm:table-cell';
// Long names wrap on a phone, so the profit column still fits.
const NAME_CELL = 'whitespace-normal sm:whitespace-nowrap';

interface Props {
    period: Period;
    date: string;
    days: { first: string; last: string };
    total: Earnings;
    net_profit: NetProfit;
    payments: Payments;
    /** Already taken off the sales. */
    discounts: number;
    /** Keyed by store day, oldest first. */
    earnings: Record<string, Earnings>;
    stock_notes: StockNote[];
    /** Most profitable first. */
    product_earnings: ProductEarnings[];
    hourly: HourlySales;
    /** Oldest first, cancelled ones too. */
    cash_outs: CashOutEntry[];
    negative_stock: Product[];
    /** Offline sales whose numbers don't match the server's, whatever their date. */
    sales_to_review: Sale[];
    /** Offline shifts that wait for pemilik before they're paid, whatever their date. */
    shifts_to_review: ShiftSummary[];
    /** Customers with bon unpaid too long as of today, whatever the period. */
    overdue_customers: CustomerWithDebt[];
    /** Active products about to run out as of today, whatever the period. */
    running_out: ProductStock[];
    /** Active products kept as many days as they stay fresh as of today, whatever the period. */
    aging: AgingProduct[];
    /** Waiting orders due today or late, whatever the period. */
    orders_due: Order[];
    today: string;
    shifts: ShiftSummary[];
}

export default function ReportsStore(props: Props) {
    const {
        period,
        date,
        days,
        total,
        net_profit,
        payments,
        discounts,
        earnings,
        stock_notes,
        product_earnings,
        hourly,
        cash_outs,
    } = props;
    const { negative_stock, running_out, sales_to_review, shifts_to_review, overdue_customers, shifts } = props;
    const { aging, orders_due, today } = props;
    const range = formatDays(days.first, days.last);

    return (
        <AppLayout title="Laporan" wide>
            <PageHeader
                title="Laporan"
                description={range}
                actions={<PeriodPicker path="/reports" period={period} date={date} />}
            />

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
                    {(net_profit.wages > 0 || net_profit.expenses > 0) && (
                        <NetProfitLedger netProfit={net_profit} date={date} />
                    )}
                    {discounts > 0 && (
                        <p className="mt-4 text-sm text-ink/60">
                            Diskon yang diberikan {formatRupiah(discounts)}, sudah dikurangi dari penjualan.
                        </p>
                    )}
                </Panel>
                <ToCheck
                    negativeStock={negative_stock}
                    runningOut={running_out}
                    aging={aging}
                    salesToReview={sales_to_review}
                    uncountedShifts={shifts.filter((shift) => shift.is_uncounted)}
                    shiftsToReview={shifts_to_review}
                    overdueCustomers={overdue_customers}
                    ordersDue={orders_due}
                    today={today}
                />
            </div>

            <ProductTable products={product_earnings} total={total} />
            <HourlySection hourly={hourly} period={period} />

            {period === 'hari' ? <StockNotes notes={stock_notes} /> : <Days earnings={earnings} />}

            <Section title="Kas keluar">
                {cash_outs.length === 0 ? (
                    <EmptyState>Tidak ada uang yang diambil dari laci.</EmptyState>
                ) : (
                    <CashOutTable cashOuts={cash_outs} />
                )}
            </Section>

            <Section title="Shift">
                <ShiftTable shifts={shifts} />
            </Section>
        </AppLayout>
    );
}

function EarningsLedger({ total }: { total: Earnings }) {
    return (
        <dl className="text-sm tabular-nums">
            <LedgerRow label={`Penjualan, ${total.transactions} transaksi`}>
                {formatRupiah(total.sales + total.returns)}
            </LedgerRow>
            {total.returns > 0 && <LedgerRow label="Retur">{formatRupiah(-total.returns)}</LedgerRow>}
            {total.tax !== 0 && <LedgerRow label="Pajak untuk disetor">{formatRupiah(-total.tax)}</LedgerRow>}
            <LedgerRow label="Modal buah terjual">{formatRupiah(-total.cost)}</LedgerRow>
            <LedgerRow label="Buah terbuang">{formatRupiah(-total.discarded)}</LedgerRow>
            {total.stock_difference !== 0 && (
                <LedgerRow label="Selisih stok opname">{formatRupiah(total.stock_difference)}</LedgerRow>
            )}
            {total.store_costs > 0 && <LedgerRow label="Biaya toko">{formatRupiah(-total.store_costs)}</LedgerRow>}
            {total.forfeited_deposits > 0 && (
                <LedgerRow label="DP hangus">{formatRupiah(total.forfeited_deposits)}</LedgerRow>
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

/**
 * Below the profit, which leaves wages and costs outside the drawer out, so a payday or the rent
 * doesn't hide how the store did.
 */
function NetProfitLedger({ netProfit, date }: { netProfit: NetProfit; date: string }) {
    return (
        <div className="mt-5 border-t border-ink/10 pt-4">
            <dl className="text-sm tabular-nums">
                {netProfit.wages > 0 && <LedgerRow label="Gaji dibayar">{formatRupiah(-netProfit.wages)}</LedgerRow>}
                {netProfit.expenses > 0 && (
                    <LedgerRow label="Biaya di luar laci">{formatRupiah(-netProfit.expenses)}</LedgerRow>
                )}
                <div className="flex items-baseline justify-between gap-4 py-1.5">
                    <dt className="font-medium">Laba bersih</dt>
                    <dd className={`font-serif text-xl ${netProfit.net < 0 ? 'text-brick' : 'text-pine'}`}>
                        {formatRupiah(netProfit.net)}
                    </dd>
                </div>
            </dl>
            <p className="mt-2 flex flex-wrap items-baseline gap-x-4 gap-y-1 text-sm text-ink/60">
                <span>Dihitung di hari dibayar.</span>
                {netProfit.wages > 0 && (
                    <TextLink href="/payrolls" icon>
                        Lihat gaji
                    </TextLink>
                )}
                {netProfit.expenses > 0 && (
                    <TextLink href={`/expenses?date=${date}`} icon>
                        Lihat biaya
                    </TextLink>
                )}
            </p>
        </div>
    );
}

function HourlySection({ hourly, period }: { hourly: HourlySales; period: Period }) {
    const isAverage = period !== 'hari';
    const counted = isAverage
        ? `Rata-rata per hari dari ${hourly.open_days} hari yang ada penjualan, jam toko (WIB).`
        : 'Jam toko (WIB).';

    return (
        <Section
            title="Per jam"
            description={`${counted} Batang menunjukkan jumlah transaksi. Jam 08 berarti 08.00 sampai 08.59.`}
        >
            {hourly.hours.length === 0 ? (
                <EmptyState>Tidak ada penjualan di periode ini.</EmptyState>
            ) : (
                <HourlyChart hourly={hourly} isAverage={isAverage} />
            )}
        </Section>
    );
}

function ProductTable({ products, total }: { products: ProductEarnings[]; total: Earnings }) {
    // Shown only for a range that had a stock count, like the days table.
    const hasStockCount = products.some((product) => product.stock_difference !== 0);
    const rounding = roundingOf(total, products);

    return (
        <Section
            title="Per produk"
            description="Penjualan setelah diskon, tanpa pajak. Laba sudah dikurangi modal, buah terbuang, dan selisih stok opname."
        >
            {products.length === 0 ? (
                <EmptyState>Belum ada penjualan atau buah terbuang.</EmptyState>
            ) : (
                <DataTable>
                    <thead>
                        <tr>
                            <th>Produk</th>
                            <th className={`${WIDE_ONLY} text-right`}>Terjual</th>
                            <th className="text-right">Penjualan</th>
                            <th className={`${WIDE_ONLY} text-right`}>Modal</th>
                            <th className={`${WIDE_ONLY} text-right`}>Terbuang</th>
                            {hasStockCount && <th className={`${WIDE_ONLY} text-right`}>Selisih stok</th>}
                            <th className="text-right">Laba</th>
                        </tr>
                    </thead>
                    <tbody>
                        {products.map((product) => (
                            <ProductRow key={product.product_id} product={product} hasStockCount={hasStockCount} />
                        ))}
                    </tbody>
                    <tfoot className="[&_tr]:border-t [&_tr]:border-ink/10">
                        {rounding !== 0 && (
                            <tr className="text-ink/60">
                                <td className={NAME_CELL}>Pembulatan total ke Rp500</td>
                                <td className={WIDE_ONLY} />
                                <td className="text-right">{formatRupiah(rounding)}</td>
                                <td className={WIDE_ONLY} />
                                <td className={WIDE_ONLY} />
                                {hasStockCount && <td className={WIDE_ONLY} />}
                                <td className="text-right">{formatRupiah(rounding)}</td>
                            </tr>
                        )}
                        {total.store_costs > 0 && (
                            <ProfitOnlyRow
                                label="Biaya toko"
                                amount={-total.store_costs}
                                hasStockCount={hasStockCount}
                            />
                        )}
                        {total.forfeited_deposits > 0 && (
                            <ProfitOnlyRow
                                label="DP hangus"
                                amount={total.forfeited_deposits}
                                hasStockCount={hasStockCount}
                            />
                        )}
                        <tr className="font-medium">
                            <td>Jumlah</td>
                            <td className={WIDE_ONLY} />
                            <td className="text-right">{formatRupiah(total.sales - total.tax)}</td>
                            <td className={`${WIDE_ONLY} text-right`}>{formatRupiah(total.cost)}</td>
                            <td className={`${WIDE_ONLY} text-right`}>{formatRupiah(total.discarded)}</td>
                            {hasStockCount && (
                                <td className={`${WIDE_ONLY} text-right`}>{formatRupiah(total.stock_difference)}</td>
                            )}
                            <td className={`text-right ${total.profit < 0 ? 'text-brick' : ''}`}>
                                {formatRupiah(total.profit)}
                            </td>
                        </tr>
                    </tfoot>
                </DataTable>
            )}
        </Section>
    );
}

interface ProfitOnlyRowProps {
    label: string;
    amount: number;
    hasStockCount: boolean;
}

/** Money that changes the profit without a product, like store costs. */
function ProfitOnlyRow({ label, amount, hasStockCount }: ProfitOnlyRowProps) {
    return (
        <tr className="text-ink/60">
            <td className={NAME_CELL}>{label}</td>
            <td className={WIDE_ONLY} />
            <td />
            <td className={WIDE_ONLY} />
            <td className={WIDE_ONLY} />
            {hasStockCount && <td className={WIDE_ONLY} />}
            <td className="text-right">{formatRupiah(amount)}</td>
        </tr>
    );
}

function ProductRow({ product, hasStockCount }: { product: ProductEarnings; hasStockCount: boolean }) {
    const sold = product.sold > 0 ? formatQuantity(product.sell_by, product.sold) : '—';

    return (
        <tr>
            <td className={NAME_CELL}>
                <span className="font-medium">{product.product_name}</span>
                <span className="block text-ink/60 sm:hidden">{productQuantities(product)}</span>
            </td>
            <td className={`${WIDE_ONLY} text-right`}>{sold}</td>
            <td className="text-right">{formatRupiah(product.sales)}</td>
            <td className={`${WIDE_ONLY} text-right`}>{formatRupiah(product.cost)}</td>
            <td className={`${WIDE_ONLY} text-right`}>
                {product.discarded_quantity > 0 ? (
                    <>
                        {formatRupiah(product.discarded)}
                        <span className="block text-ink/60">
                            {formatQuantity(product.sell_by, product.discarded_quantity)}
                        </span>
                    </>
                ) : (
                    '—'
                )}
            </td>
            {hasStockCount && (
                <td className={`${WIDE_ONLY} text-right`}>
                    {product.stock_difference === 0 ? '—' : formatRupiah(product.stock_difference)}
                </td>
            )}
            <td className={`text-right font-medium ${product.profit < 0 ? 'text-brick' : ''}`}>
                {formatRupiah(product.profit)}
            </td>
        </tr>
    );
}

function Days({ earnings }: { earnings: Record<string, Earnings> }) {
    const days = Object.entries(earnings);
    // Shown only for a range that had them, so the table stays narrow.
    const hasStockCount = days.some(([, amounts]) => amounts.stock_difference !== 0);
    const hasStoreCosts = days.some(([, amounts]) => amounts.store_costs > 0);

    return (
        <Section title="Per hari">
            {days.length === 0 ? (
                <EmptyState>Belum ada penjualan.</EmptyState>
            ) : (
                <DataTable>
                    <thead>
                        <tr>
                            <th>Tanggal</th>
                            <th className={`${WIDE_ONLY} text-right`}>Transaksi</th>
                            <th className="text-right">Penjualan</th>
                            <th className={`${WIDE_ONLY} text-right`}>Terbuang</th>
                            {hasStockCount && <th className={`${WIDE_ONLY} text-right`}>Selisih stok</th>}
                            {hasStoreCosts && <th className={`${WIDE_ONLY} text-right`}>Biaya toko</th>}
                            <th className="text-right">Laba</th>
                        </tr>
                    </thead>
                    <tbody>
                        {days.map(([day, amounts]) => (
                            <tr key={day}>
                                <td className={NAME_CELL}>
                                    <Link
                                        href={`/reports?period=hari&date=${day}`}
                                        className="font-medium text-pine hover:underline"
                                    >
                                        {formatDay(day)}
                                    </Link>
                                    <span className="block text-ink/60 sm:hidden">
                                        {amounts.transactions} transaksi
                                    </span>
                                </td>
                                <td className={`${WIDE_ONLY} text-right`}>{amounts.transactions}</td>
                                <td className="text-right">{formatRupiah(amounts.sales)}</td>
                                <td className={`${WIDE_ONLY} text-right`}>{formatRupiah(amounts.discarded)}</td>
                                {hasStockCount && (
                                    <td className={`${WIDE_ONLY} text-right`}>
                                        {formatRupiah(amounts.stock_difference)}
                                    </td>
                                )}
                                {hasStoreCosts && (
                                    <td className={`${WIDE_ONLY} text-right`}>{formatRupiah(amounts.store_costs)}</td>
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
                            <th className={WIDE_ONLY}>Produk</th>
                            <th className={`${WIDE_ONLY} text-right`}>Jumlah</th>
                            <th className="text-right">Nilai</th>
                            <th className={WIDE_ONLY}>Keterangan</th>
                            <th className={WIDE_ONLY}>Dicatat</th>
                        </tr>
                    </thead>
                    <tbody>
                        {notes.map((note) => (
                            <StockNoteRow key={note.id} note={note} />
                        ))}
                    </tbody>
                </DataTable>
            )}
        </Section>
    );
}

/** On a phone, what the hidden columns hold sits under the kind of note. */
function StockNoteRow({ note }: { note: StockNote }) {
    const quantity = formatQuantity(note.sell_by, note.quantity);
    const detail = describeNote(note);
    const recorded = `${note.user_name}, ${formatStoreTime(note.created_at)}`;

    return (
        <tr className="align-top">
            <td className={NAME_CELL}>
                <span className="font-medium">{MOVEMENT_LABELS[note.kind]}</span>
                <span className="block text-ink/60 sm:hidden">
                    {note.product_name}, {quantity}
                </span>
                <span className="block text-ink/60 sm:hidden">{detail ? `${detail} · ${recorded}` : recorded}</span>
            </td>
            <td className={WIDE_ONLY}>{note.product_name}</td>
            <td className={`${WIDE_ONLY} text-right`}>{quantity}</td>
            <td className="text-right">{formatRupiah(note.cost)}</td>
            <td className={`${WIDE_ONLY} whitespace-normal`}>{detail ?? '—'}</td>
            <td className={WIDE_ONLY}>{recorded}</td>
        </tr>
    );
}
