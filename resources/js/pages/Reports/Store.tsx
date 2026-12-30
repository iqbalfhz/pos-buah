import { Link, usePage } from '@inertiajs/react';
import { FileSpreadsheet, FileText, Printer, Send } from 'lucide-react';
import type { ReactNode } from 'react';

import ChangeLine from '@/components/ChangeLine';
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
import { changeFrom, profitChangeFrom } from '@/lib/dashboard';
import { formatQuantity, formatRupiah } from '@/lib/products';
import {
    cashierCounts,
    describeNote,
    drawerNotes,
    formatComparedDays,
    formatDay,
    formatDays,
    formatMonth,
    MOVEMENT_LABELS,
    markdownSold,
    productQuantities,
    purchaseCounts,
    purchaseTotals,
    roundingOf,
    supplierLabel,
    type PurchaseTotals,
} from '@/lib/reports';
import { formatStoreDay, formatStoreTime } from '@/lib/shifts';
import { reportRecapText, whatsappShareLink } from '@/lib/whatsapp';
import type {
    AgingProduct,
    CashierSales,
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
    SharedProps,
    ShiftSummary,
    StockNote,
    SupplierPurchases,
    UncheckedDay,
} from '@/types';

const REPORT_PERIODS: Period[] = ['hari', 'minggu', 'bulan', 'tahun'];
const WIDE_ONLY = 'hidden sm:table-cell';
// Long names wrap on a phone, so the profit column still fits.
const NAME_CELL = 'whitespace-normal sm:whitespace-nowrap';
const FILE_LINK = 'inline-flex items-center gap-1.5 text-sm font-medium text-pine hover:underline';

interface Props {
    period: Period;
    date: string;
    days: { first: string; last: string };
    total: Earnings;
    /** The period before, cut at the same day while this one still runs. */
    previous_days: { first: string; last: string };
    previous_total: Earnings;
    net_profit: NetProfit;
    payments: Payments;
    /** Already taken off the sales. */
    discounts: number;
    /** Keyed by store day, oldest first. A year's are keyed by each month's first day. */
    earnings: Record<string, Earnings>;
    stock_notes: StockNote[];
    /** Most profitable first. */
    product_earnings: ProductEarnings[];
    hourly: HourlySales;
    /** Biggest sales first. */
    cashiers: CashierSales[];
    /** Biggest purchases first, entries without a supplier last. */
    supplier_purchases: SupplierPurchases[];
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
    /** Store days with QRIS or transfers nobody found in the account two days on, whatever the period. */
    unchecked_payments: UncheckedDay[];
    today: string;
    /** A year's are only those whose drawer came up short or over, or nobody counted. */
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
        cashiers,
        supplier_purchases,
        cash_outs,
    } = props;
    const { negative_stock, running_out, sales_to_review, shifts_to_review, overdue_customers, shifts } = props;
    const { aging, orders_due, unchecked_payments, today, previous_days, previous_total } = props;
    const range = formatDays(days.first, days.last);
    const before = formatComparedDays(previous_days.first, previous_days.last);
    const sinceBefore = { from: before, missing: `Belum ada di ${before}` };
    const breakdown = <ProfitBreakdown total={total} netProfit={net_profit} discounts={discounts} date={date} />;
    const recap = reportRecapText({
        store: usePage<SharedProps>().props.name,
        range,
        before,
        total,
        previousTotal: previous_total,
        payments,
        netProfit: net_profit,
        cashOuts: cash_outs,
        cashiers,
    });

    return (
        <AppLayout title="Laporan" wide>
            <PageHeader
                title="Laporan"
                description={
                    <>
                        <p>{range}</p>
                        <ReportFiles period={period} date={date} recap={recap} />
                    </>
                }
                actions={<PeriodPicker path="/reports" period={period} date={date} periods={REPORT_PERIODS} />}
            />

            <div className="print:hidden">
                <FigureRow label={range}>
                    <Figure label="Penjualan" value={formatRupiah(total.sales)} isHero>
                        <ChangeLine change={changeFrom(previous_total.sales, total.sales)} {...sinceBefore} />
                    </Figure>
                    <Figure label="Transaksi" value={String(total.transactions)}>
                        <ChangeLine
                            change={changeFrom(previous_total.transactions, total.transactions)}
                            {...sinceBefore}
                        />
                    </Figure>
                    <Figure label="Laba" value={formatRupiah(total.profit)} isLoss={total.profit < 0}>
                        <ChangeLine change={profitChangeFrom(previous_total.profit, total.profit)} {...sinceBefore} />
                    </Figure>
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
                        <div className="mt-4">{breakdown}</div>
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
                        uncheckedPayments={unchecked_payments}
                        today={today}
                    />
                </div>

                <ProductTable products={product_earnings} total={total} />
                <HourlySection hourly={hourly} period={period} />

                {period === 'hari' ? <StockNotes notes={stock_notes} /> : <Days earnings={earnings} period={period} />}

                <Section title="Kas keluar">
                    {cash_outs.length === 0 ? (
                        <EmptyState>Tidak ada uang yang diambil dari laci.</EmptyState>
                    ) : (
                        <CashOutTable cashOuts={cash_outs} />
                    )}
                </Section>

                <SupplierTable purchases={supplier_purchases} />
                <CashierTable cashiers={cashiers} />

                <Section
                    title="Shift"
                    description={
                        period === 'tahun' ? 'Hanya shift yang lacinya kurang, lebih, atau belum dihitung.' : undefined
                    }
                >
                    <ShiftTable shifts={shifts} />
                </Section>
            </div>

            <PrintedReport range={range} breakdown={breakdown} payments={payments}>
                <SupplierTable purchases={supplier_purchases} />
                <CashierTable cashiers={cashiers} />
                {period !== 'hari' && <Days earnings={earnings} period={period} />}
            </PrintedReport>
        </AppLayout>
    );
}

/** Files of the period shown, for a spreadsheet or for paper, and its recap for a chat. */
function ReportFiles({ period, date, recap }: { period: Period; date: string; recap: string }) {
    const query = `period=${period}&date=${date}`;

    return (
        <p className="mt-3 flex flex-wrap items-center gap-x-5 gap-y-2">
            <span className="text-sm text-ink/60">Unduh</span>
            <a href={`/report-days?${query}`} download className={FILE_LINK}>
                <FileText size={15} aria-hidden />
                CSV per hari
            </a>
            <a href={`/report-sales?${query}`} download className={FILE_LINK}>
                <FileText size={15} aria-hidden />
                CSV per transaksi
            </a>
            <a href={`/report-workbook?${query}`} download className={FILE_LINK}>
                <FileSpreadsheet size={15} aria-hidden />
                Excel
            </a>
            <button type="button" onClick={() => window.print()} className={FILE_LINK}>
                <Printer size={15} aria-hidden />
                Cetak / PDF
            </button>
            <button
                type="button"
                onClick={() => window.open(whatsappShareLink(recap), '_blank', 'noopener,noreferrer')}
                className={FILE_LINK}
            >
                <Send size={15} aria-hidden />
                Rekap ke WhatsApp
            </button>
        </p>
    );
}

interface ProfitBreakdownProps {
    total: Earnings;
    netProfit: NetProfit;
    discounts: number;
    date: string;
}

function ProfitBreakdown({ total, netProfit, discounts, date }: ProfitBreakdownProps) {
    return (
        <>
            <EarningsLedger total={total} />
            {(netProfit.wages > 0 || netProfit.expenses > 0) && <NetProfitLedger netProfit={netProfit} date={date} />}
            {discounts > 0 && (
                <p className="mt-4 text-sm text-ink/60">
                    Diskon yang diberikan {formatRupiah(discounts)}, sudah dikurangi dari penjualan.
                </p>
            )}
        </>
    );
}

interface PrintedReportProps {
    range: string;
    breakdown: ReactNode;
    payments: Payments;
    /** What follows the summary, like the suppliers, the cashiers, and the days or months of a longer period. */
    children: ReactNode;
}

/** The summary on A4, which the print dialog can also save as a PDF. */
function PrintedReport({ range, breakdown, payments, children }: PrintedReportProps) {
    const store = usePage<SharedProps>().props.name;

    return (
        <article className="hidden text-ink [page:report] print:block">
            <header className="flex items-end justify-between gap-6 border-b border-ink/30 pb-3">
                <div>
                    <p className="font-serif text-3xl">{store}</p>
                    <p className="mt-1">Laporan {range}</p>
                </div>
                <p className="text-sm text-ink/60">Dicetak {formatStoreDay(Date.now())}</p>
            </header>
            <div className="mt-6 grid grid-cols-[minmax(0,3fr)_minmax(0,2fr)] items-start gap-10">
                <section>
                    <h2 className="font-serif text-xl">Rincian laba</h2>
                    <div className="mt-3">{breakdown}</div>
                </section>
                <section>
                    <h2 className="font-serif text-xl">Uang masuk</h2>
                    <div className="mt-3">
                        <PaymentTotals payments={payments} />
                    </div>
                </section>
            </div>
            {children}
        </article>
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
            {total.shipping_fees > 0 && <LedgerRow label="Ongkir">{formatRupiah(total.shipping_fees)}</LedgerRow>}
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
                    <span className="print:hidden">
                        <TextLink href="/payrolls" icon>
                            Lihat gaji
                        </TextLink>
                    </span>
                )}
                {netProfit.expenses > 0 && (
                    <span className="print:hidden">
                        <TextLink href={`/expenses?date=${date}`} icon>
                            Lihat biaya
                        </TextLink>
                    </span>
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
            <td className={`${WIDE_ONLY} text-right`}>
                {sold}
                {product.markdown_sold > 0 && <span className="block text-ink/60">{markdownSold(product)}</span>}
            </td>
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

function CashierTable({ cashiers }: { cashiers: CashierSales[] }) {
    return (
        <Section
            title="Per kasir"
            description="Penjualan sudah dikurangi retur. Struk batal dan retur dihitung untuk kasir yang membuat struknya. Laci dari shift yang dibuka di periode ini."
        >
            {cashiers.length === 0 ? (
                <EmptyState>Belum ada yang berjualan atau membuka shift.</EmptyState>
            ) : (
                <DataTable>
                    <thead>
                        <tr>
                            <th>Kasir</th>
                            <th className={`${WIDE_ONLY} text-right`}>Transaksi</th>
                            <th className="text-right">Penjualan</th>
                            <th className={`${WIDE_ONLY} text-right`}>Struk batal</th>
                            <th className={`${WIDE_ONLY} text-right`}>Retur</th>
                            <th className="text-right">Laci</th>
                        </tr>
                    </thead>
                    <tbody>
                        {cashiers.map((cashier) => (
                            <CashierRow key={cashier.user_id} cashier={cashier} />
                        ))}
                    </tbody>
                </DataTable>
            )}
        </Section>
    );
}

function SupplierTable({ purchases }: { purchases: SupplierPurchases[] }) {
    const totals = purchaseTotals(purchases);

    return (
        <Section
            title="Per pemasok"
            description="Stok masuk yang tidak dibatalkan, dan retur di hari returnya dicatat. Belum lunas: sisa tempo hari ini dari stok masuk periode ini."
        >
            {purchases.length === 0 ? (
                <EmptyState>Tidak ada stok masuk atau retur ke pemasok.</EmptyState>
            ) : (
                <DataTable>
                    <thead>
                        <tr>
                            <th>Pemasok</th>
                            <th className={`${WIDE_ONLY} text-right`}>Stok masuk</th>
                            <th className={`${WIDE_ONLY} text-right`}>Dibeli</th>
                            <th className={`${WIDE_ONLY} text-right`}>Retur</th>
                            <th className="text-right">Bersih</th>
                            <th className="text-right">Belum lunas</th>
                        </tr>
                    </thead>
                    <tbody>
                        {purchases.map((row) => (
                            <tr key={row.supplier_id ?? 'none'} className="align-top">
                                <td className={NAME_CELL}>
                                    <span className={row.supplier_id === null ? 'text-ink/60' : 'font-medium'}>
                                        {supplierLabel(row)}
                                    </span>
                                    <span className="block text-ink/60 sm:hidden">{purchaseCounts(row)}</span>
                                </td>
                                <PurchaseCells amounts={row} />
                            </tr>
                        ))}
                    </tbody>
                    {purchases.length > 1 && (
                        <tfoot className="[&_tr]:border-t [&_tr]:border-ink/10">
                            <tr className="font-medium">
                                <td>Jumlah</td>
                                <PurchaseCells amounts={totals} />
                            </tr>
                        </tfoot>
                    )}
                </DataTable>
            )}
        </Section>
    );
}

function PurchaseCells({ amounts }: { amounts: PurchaseTotals }) {
    return (
        <>
            <td className={`${WIDE_ONLY} text-right`}>{amounts.entries}</td>
            <td className={`${WIDE_ONLY} text-right`}>{formatRupiah(amounts.bought)}</td>
            <td className={`${WIDE_ONLY} text-right`}>
                {amounts.returned > 0 ? formatRupiah(-amounts.returned) : '—'}
            </td>
            <td className="text-right">{formatRupiah(amounts.net)}</td>
            <td className="text-right">{amounts.unpaid > 0 ? formatRupiah(amounts.unpaid) : '—'}</td>
        </>
    );
}

function CashierRow({ cashier }: { cashier: CashierSales }) {
    return (
        <tr className="align-top">
            <td className={NAME_CELL}>
                <span className="font-medium">{cashier.name}</span>
                <span className="block text-ink/60 sm:hidden">{cashierCounts(cashier)}</span>
            </td>
            <td className={`${WIDE_ONLY} text-right`}>{cashier.transactions}</td>
            <td className="text-right">{formatRupiah(cashier.sales)}</td>
            <td className={`${WIDE_ONLY} text-right`}>
                <CountedAmount count={cashier.voids} amount={cashier.voided} unit="struk" />
            </td>
            <td className={`${WIDE_ONLY} text-right`}>
                <CountedAmount count={cashier.returns} amount={cashier.refunded} unit="retur" />
            </td>
            <td className="text-right whitespace-normal sm:whitespace-nowrap">
                <DrawerNotes cashier={cashier} />
            </td>
        </tr>
    );
}

function CountedAmount({ count, amount, unit }: { count: number; amount: number; unit: string }) {
    if (count === 0) {
        return '—';
    }

    return (
        <>
            {formatRupiah(amount)}
            <span className="block text-ink/60">
                {count} {unit}
            </span>
        </>
    );
}

function DrawerNotes({ cashier }: { cashier: CashierSales }) {
    const notes = drawerNotes(cashier);
    if (notes.length === 0) {
        return '—';
    }

    return notes.map((note) => (
        <span key={note.text} className={`block ${note.isShort ? 'text-brick' : ''}`}>
            {note.text}
        </span>
    ));
}

/** Each day of a week or a month, or each month of a year, linking to its own report. */
function Days({ earnings, period }: { earnings: Record<string, Earnings>; period: Period }) {
    const days = Object.entries(earnings);
    const isYear = period === 'tahun';
    // Shown only for a range that had them, so the table stays narrow.
    const hasStockCount = days.some(([, amounts]) => amounts.stock_difference !== 0);
    const hasStoreCosts = days.some(([, amounts]) => amounts.store_costs > 0);

    return (
        <Section title={isYear ? 'Per bulan' : 'Per hari'}>
            {days.length === 0 ? (
                <EmptyState>Belum ada penjualan.</EmptyState>
            ) : (
                <DataTable>
                    <thead>
                        <tr>
                            <th>{isYear ? 'Bulan' : 'Tanggal'}</th>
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
                                        href={`/reports?period=${isYear ? 'bulan' : 'hari'}&date=${day}`}
                                        className="font-medium text-pine hover:underline"
                                    >
                                        {isYear ? formatMonth(day) : formatDay(day)}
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
