import { Link, usePage } from '@inertiajs/react';
import { type LucideIcon, Minus, TrendingDown, TrendingUp } from 'lucide-react';

import DaysLeft from '@/components/DaysLeft';
import EarningsChart from '@/components/EarningsChart';
import { Figure, FigureRow } from '@/components/Figures';
import Panel from '@/components/Panel';
import PaymentTotals from '@/components/PaymentTotals';
import TextLink from '@/components/TextLink';
import ToCheck from '@/components/ToCheck';
import AppLayout from '@/layouts/AppLayout';
import { type Change, changeFrom, greeting } from '@/lib/dashboard';
import { formatQuantity, formatRupiah } from '@/lib/products';
import { formatDay, salesOf } from '@/lib/reports';
import { PAYMENT_LABELS } from '@/lib/sales';
import { formatStoreClock, SHIFT_LABELS, useNow } from '@/lib/shifts';
import type {
    AgingProduct,
    BestSeller,
    CurrentShift,
    CustomerWithDebt,
    DayEarnings,
    Order,
    Payments,
    Product,
    ProductStock,
    Sale,
    SharedProps,
    ShiftSummary,
    User,
} from '@/types';

interface StoreProps {
    today: string;
    /** The last 7 store days, oldest first, ending today. */
    days: DayEarnings[];
    payments: Payments;
    best_sellers: BestSeller[];
    negative_stock: Product[];
    sales_to_review: Sale[];
    uncounted_shifts: ShiftSummary[];
    /** Offline shifts that wait for pemilik before they're paid. */
    shifts_to_review: ShiftSummary[];
    /** Customers with bon unpaid longer than Pengaturan allow, longest first. */
    overdue_customers: CustomerWithDebt[];
    /** Active products about to run out, the soonest first. */
    running_out: ProductStock[];
    /** Active products kept as many days as they stay fresh, the oldest first. */
    aging: AgingProduct[];
    /** Waiting orders due today or late, the longest late first. */
    orders_due: Order[];
    stock: ProductStock[];
}

interface CashierProps {
    today: string;
    transactions: number;
    payments: Payments;
    /** Newest first, voided ones included. */
    recent_sales: Sale[];
}

export default function Dashboard(props: StoreProps | CashierProps) {
    const { user, shift } = usePage<SharedProps & { user: User }>().props;

    return (
        <AppLayout title="Beranda" wide>
            <Greeting user={user} today={props.today} />
            {'days' in props ? <StoreDashboard {...props} /> : <CashierDashboard {...props} shift={shift} />}
        </AppLayout>
    );
}

function Greeting({ user, today }: { user: User; today: string }) {
    const now = useNow();

    return (
        <header>
            <p className="text-sm text-ink/60 lg:hidden">{formatDay(today)}</p>
            <h1 className="mt-1 font-serif text-4xl sm:text-5xl">
                {greeting(now)}, {user.name}
            </h1>
        </header>
    );
}

function StoreDashboard(props: StoreProps) {
    const { days, payments, best_sellers, negative_stock, sales_to_review, uncounted_shifts, shifts_to_review } = props;
    const { overdue_customers, running_out, aging, orders_due, stock } = props;
    const today = days[days.length - 1];
    const yesterday = days[days.length - 2];

    return (
        <>
            <FigureRow label="Hari ini" className="mt-8">
                <Figure label="Penjualan hari ini" value={formatRupiah(today.sales)} isHero>
                    <ChangeLine change={changeFrom(yesterday.sales, today.sales)} />
                </Figure>
                <Figure label="Transaksi" value={String(today.transactions)}>
                    <ChangeLine change={changeFrom(yesterday.transactions, today.transactions)} />
                </Figure>
                <Figure label="Laba" value={formatRupiah(today.profit)} isLoss={today.profit < 0}>
                    <ChangeLine change={changeFrom(yesterday.profit, today.profit)} />
                </Figure>
                <Figure label="Uang masuk">
                    <div className="mt-1">
                        <PaymentTotals payments={payments} />
                    </div>
                </Figure>
            </FigureRow>

            <div className="mt-8 grid items-start gap-6 xl:grid-cols-[minmax(0,1fr)_22rem]">
                <Panel
                    title="7 hari terakhir"
                    action={
                        <TextLink href="/reports?period=minggu" icon>
                            Laporan minggu ini
                        </TextLink>
                    }
                >
                    <EarningsChart days={days} />
                </Panel>
                <ToCheck
                    negativeStock={negative_stock}
                    runningOut={running_out}
                    aging={aging}
                    salesToReview={sales_to_review}
                    uncountedShifts={uncounted_shifts}
                    shiftsToReview={shifts_to_review}
                    overdueCustomers={overdue_customers}
                    ordersDue={orders_due}
                    today={props.today}
                />
            </div>

            <div className="mt-6 grid items-start gap-6 lg:grid-cols-2">
                <BestSellers sellers={best_sellers} />
                <Panel title="Stok" action={<TextLink href="/products">Kelola produk</TextLink>}>
                    <StockList products={stock} />
                </Panel>
            </div>
        </>
    );
}

const CHANGE_STYLES: Record<'up' | 'down' | 'same', { icon: LucideIcon; color: string; word: string }> = {
    up: { icon: TrendingUp, color: 'text-pine', word: 'Naik' },
    down: { icon: TrendingDown, color: 'text-brick', word: 'Turun' },
    same: { icon: Minus, color: 'text-ink/60', word: 'Sama' },
};

/** Up is always good here: more sales, more transactions, more profit. */
function ChangeLine({ change }: { change: Change }) {
    if (change === null) {
        return <p className="mt-2 text-sm text-ink/50">Kemarin belum ada</p>;
    }

    const { icon: Icon, color, word } = CHANGE_STYLES[change.direction];

    return (
        <p className={`mt-2 flex items-center gap-1.5 text-sm ${color}`}>
            <Icon size={16} aria-hidden />
            {change.direction === 'same' ? 'Sama dengan kemarin' : `${word} ${change.percent}% dari kemarin`}
        </p>
    );
}

function BestSellers({ sellers }: { sellers: BestSeller[] }) {
    const most = sellers[0]?.sales ?? 0;

    return (
        <Panel title="Terlaris hari ini">
            {sellers.length === 0 ? (
                <p className="mt-4 text-sm text-ink/60">Belum ada penjualan hari ini.</p>
            ) : (
                <ol className="mt-4 flex flex-col gap-4">
                    {sellers.map((seller, index) => (
                        <li
                            key={seller.product_id}
                            className="grid grid-cols-[1.5rem_minmax(0,1fr)_auto] gap-x-3 text-sm"
                        >
                            <span className="text-ink/40 tabular-nums">{index + 1}</span>
                            <div className="min-w-0">
                                <p className="truncate font-medium">{seller.product_name}</p>
                                <p className="text-ink/60">{formatQuantity(seller.sell_by, seller.quantity)}</p>
                            </div>
                            <span className="tabular-nums">{formatRupiah(seller.sales)}</span>
                            <div className="col-start-2 col-end-4 mt-2 h-1.5 rounded-full bg-ink/[0.06]">
                                <div
                                    className="h-full rounded-full bg-chart-sales"
                                    style={{ width: `${(seller.sales / most) * 100}%` }}
                                />
                            </div>
                        </li>
                    ))}
                </ol>
            )}
        </Panel>
    );
}

function StockList({ products }: { products: ProductStock[] }) {
    if (products.length === 0) {
        return <p className="mt-4 text-sm text-ink/60">Belum ada produk aktif.</p>;
    }

    return (
        <ul className="mt-3 max-h-80 divide-y divide-ink/10 overflow-y-auto pr-1 text-sm">
            {products.map((product) => (
                <li key={product.id} className="flex items-baseline justify-between gap-4 py-2.5">
                    <span className="truncate">{product.name}</span>
                    <span className="shrink-0 text-right tabular-nums">
                        <span className={product.stock < 0 ? 'font-medium text-brick' : ''}>
                            {product.stock < 0
                                ? `minus ${formatQuantity(product.sell_by, -product.stock)}`
                                : formatQuantity(product.sell_by, product.stock)}
                        </span>
                        {product.days_left !== null && (
                            <span className="ml-2 text-xs">
                                <DaysLeft product={product} />
                            </span>
                        )}
                    </span>
                </li>
            ))}
        </ul>
    );
}

function CashierDashboard({
    transactions,
    payments,
    recent_sales,
    shift,
}: CashierProps & { shift: CurrentShift | null }) {
    const sales = salesOf(payments);

    return (
        <>
            {shift && (
                <section className="mt-8 flex flex-wrap items-end justify-between gap-6 rounded-2xl bg-pine-deep p-6 text-paper sm:p-8">
                    <div>
                        <p className="text-sm text-paper/60">Shift yang sedang berjalan</p>
                        <p className="mt-1 font-serif text-4xl">{SHIFT_LABELS[shift.kind]}</p>
                        <p className="mt-2 text-sm text-paper/70">
                            Dibuka jam {formatStoreClock(shift.opened_at)}, uang awal laci{' '}
                            {formatRupiah(shift.opening_cash)}
                        </p>
                    </div>
                    <div className="flex flex-wrap gap-3">
                        <Link
                            href="/sales/create"
                            className="rounded-full bg-paper px-6 py-3 font-medium text-pine-deep transition-colors hover:bg-mint"
                        >
                            Buka kasir
                        </Link>
                        <Link
                            href={`/shifts/${shift.id}/edit`}
                            className="rounded-full px-6 py-3 font-medium text-paper ring-1 ring-paper/30 transition-colors hover:bg-paper/10"
                        >
                            Tutup shift
                        </Link>
                    </div>
                </section>
            )}

            <div className="mt-8 grid items-start gap-6 lg:grid-cols-2">
                <section>
                    <p className="text-sm text-ink/60">Penjualan Anda hari ini</p>
                    <p className="mt-1 text-5xl font-semibold tracking-tight">{formatRupiah(sales)}</p>
                    <p className="mt-2 text-sm text-ink/60">{transactions} transaksi, tanpa yang dibatalkan</p>
                    <div className="mt-6 max-w-xs">
                        <PaymentTotals payments={payments} />
                    </div>
                </section>

                <Panel title="Transaksi terakhir" action={<TextLink href="/sales">Semua riwayat</TextLink>}>
                    {recent_sales.length === 0 ? (
                        <p className="mt-4 text-sm text-ink/60">Belum ada transaksi hari ini.</p>
                    ) : (
                        <ul className="mt-3 divide-y divide-ink/10 text-sm">
                            {recent_sales.map((sale) => (
                                <li key={sale.id} className="flex items-baseline justify-between gap-4 py-3">
                                    <div className="min-w-0">
                                        <Link
                                            href={`/sales/${sale.id}`}
                                            className="font-medium text-pine hover:underline"
                                        >
                                            {sale.number}
                                        </Link>
                                        <p className="text-ink/60">
                                            {formatStoreClock(sale.created_at)}, {PAYMENT_LABELS[sale.payment_method]}
                                        </p>
                                    </div>
                                    {sale.voided_at ? (
                                        <span className="rounded-full bg-brick/10 px-2.5 py-0.5 text-xs font-medium text-brick">
                                            Dibatalkan
                                        </span>
                                    ) : (
                                        <span className="tabular-nums">{formatRupiah(sale.total)}</span>
                                    )}
                                </li>
                            ))}
                        </ul>
                    )}
                </Panel>
            </div>
        </>
    );
}
