import { Link, usePage } from '@inertiajs/react';
import {
    ArrowRight,
    CircleCheck,
    type LucideIcon,
    Minus,
    PackageX,
    TrendingDown,
    TrendingUp,
    WifiOff,
    Wallet,
} from 'lucide-react';
import type { ReactNode } from 'react';

import EarningsChart from '@/components/EarningsChart';
import Panel from '@/components/Panel';
import PaymentTotals from '@/components/PaymentTotals';
import AppLayout from '@/layouts/AppLayout';
import { type Change, changeFrom, greeting } from '@/lib/dashboard';
import { formatQuantity, formatRupiah } from '@/lib/products';
import { formatDay } from '@/lib/reports';
import { PAYMENT_LABELS } from '@/lib/sales';
import { formatStoreClock, formatStoreTime, SHIFT_LABELS, useNow } from '@/lib/shifts';
import type {
    BestSeller,
    CurrentShift,
    DayEarnings,
    PaymentMethod,
    Product,
    Sale,
    SharedProps,
    ShiftSummary,
    User,
} from '@/types';

type Payments = Record<PaymentMethod, number>;

interface StoreProps {
    today: string;
    /** The last 7 store days, oldest first, ending today. */
    days: DayEarnings[];
    payments: Payments;
    best_sellers: BestSeller[];
    negative_stock: Product[];
    sales_to_review: Sale[];
    uncounted_shifts: ShiftSummary[];
    stock: Product[];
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
    const { days, payments, best_sellers, negative_stock, sales_to_review, uncounted_shifts, stock } = props;
    const today = days[days.length - 1];
    const yesterday = days[days.length - 2];

    return (
        <>
            <section
                aria-label="Hari ini"
                className="mt-8 grid gap-6 border-y border-ink/10 py-6 md:grid-cols-[minmax(0,1.6fr)_minmax(0,1fr)_minmax(0,1fr)_minmax(0,1.2fr)] md:gap-0 md:divide-x md:divide-ink/10"
            >
                <div className="md:pr-6">
                    <p className="text-sm text-ink/60">Penjualan hari ini</p>
                    <p className="mt-1 text-5xl font-semibold tracking-tight">{formatRupiah(today.sales)}</p>
                    <ChangeLine change={changeFrom(yesterday.sales, today.sales)} />
                </div>
                <Figure label="Transaksi" value={String(today.transactions)}>
                    <ChangeLine change={changeFrom(yesterday.transactions, today.transactions)} />
                </Figure>
                <Figure label="Laba" value={formatRupiah(today.profit)} isLoss={today.profit < 0}>
                    <ChangeLine change={changeFrom(yesterday.profit, today.profit)} />
                </Figure>
                <div className="md:pl-6">
                    <p className="text-sm text-ink/60">Uang masuk</p>
                    <div className="mt-1">
                        <PaymentTotals payments={payments} />
                    </div>
                </div>
            </section>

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
                <ToCheck negativeStock={negative_stock} salesToReview={sales_to_review} shifts={uncounted_shifts} />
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

interface FigureProps {
    label: string;
    value: string;
    isLoss?: boolean;
    children: ReactNode;
}

function Figure({ label, value, isLoss = false, children }: FigureProps) {
    return (
        <div className="md:px-6">
            <p className="text-sm text-ink/60">{label}</p>
            <p className={`mt-1 text-3xl font-semibold tracking-tight ${isLoss ? 'text-brick' : ''}`}>{value}</p>
            {children}
        </div>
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

interface ToCheckProps {
    negativeStock: Product[];
    salesToReview: Sale[];
    shifts: ShiftSummary[];
}

function ToCheck({ negativeStock, salesToReview, shifts }: ToCheckProps) {
    const count = negativeStock.length + salesToReview.length + shifts.length;

    return (
        <section className="rounded-xl bg-white/70 p-5 ring-1 ring-ink/10 sm:p-6">
            <h2 className="flex items-center gap-2 font-serif text-2xl">
                Perlu dicek
                {count > 0 && (
                    <span className="rounded-full bg-brick px-2 py-0.5 font-sans text-xs font-semibold text-paper">
                        {count}
                    </span>
                )}
            </h2>

            {count === 0 ? (
                <p className="mt-4 flex items-center gap-2 text-sm text-pine">
                    <CircleCheck size={18} aria-hidden />
                    Tidak ada yang perlu dicek.
                </p>
            ) : (
                <ul className="mt-3 divide-y divide-ink/10 text-sm">
                    {negativeStock.map((product) => (
                        <CheckItem
                            key={`stock-${product.id}`}
                            icon={PackageX}
                            href="/stock-entries/create"
                            action="Catat stok masuk"
                        >
                            Stok {product.name} minus {formatQuantity(product.sell_by, -product.stock)}
                        </CheckItem>
                    ))}
                    {salesToReview.map((sale) => (
                        <CheckItem
                            key={`sale-${sale.id}`}
                            icon={WifiOff}
                            href={`/sales/${sale.id}`}
                            action="Buka struk"
                        >
                            Transaksi offline {sale.number} hitungannya berbeda
                        </CheckItem>
                    ))}
                    {shifts.map((shift) => (
                        <CheckItem
                            key={`shift-${shift.id}`}
                            icon={Wallet}
                            href={`/shifts/${shift.id}`}
                            action="Lihat shift"
                        >
                            {SHIFT_LABELS[shift.kind]} {shift.cashier}, {formatStoreTime(shift.opened_at)}, ditutup
                            tanpa hitung laci
                        </CheckItem>
                    ))}
                </ul>
            )}
        </section>
    );
}

interface CheckItemProps {
    icon: LucideIcon;
    href: string;
    action: string;
    children: ReactNode;
}

function CheckItem({ icon: Icon, href, action, children }: CheckItemProps) {
    return (
        <li className="flex gap-3 py-3">
            <Icon size={18} className="mt-0.5 shrink-0 text-brick" aria-hidden />
            <div>
                <p>{children}</p>
                <TextLink href={href}>{action}</TextLink>
            </div>
        </li>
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

function StockList({ products }: { products: Product[] }) {
    if (products.length === 0) {
        return <p className="mt-4 text-sm text-ink/60">Belum ada produk aktif.</p>;
    }

    return (
        <ul className="mt-3 max-h-80 divide-y divide-ink/10 overflow-y-auto pr-1 text-sm">
            {products.map((product) => (
                <li key={product.id} className="flex items-baseline justify-between gap-4 py-2.5">
                    <span className="truncate">{product.name}</span>
                    <span className={`shrink-0 tabular-nums ${product.stock < 0 ? 'font-medium text-brick' : ''}`}>
                        {product.stock < 0
                            ? `minus ${formatQuantity(product.sell_by, -product.stock)}`
                            : formatQuantity(product.sell_by, product.stock)}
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
    const sales = payments.cash + payments.qris + payments.transfer;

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

function TextLink({ href, icon = false, children }: { href: string; icon?: boolean; children: ReactNode }) {
    return (
        <Link href={href} className="inline-flex items-center gap-1 text-sm font-medium text-pine hover:underline">
            {children}
            {icon && <ArrowRight size={14} aria-hidden />}
        </Link>
    );
}
