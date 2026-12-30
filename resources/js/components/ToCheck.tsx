import {
    CalendarClock,
    CircleCheck,
    Clock,
    HandCoins,
    Hourglass,
    ListChecks,
    type LucideIcon,
    PackageMinus,
    PackageX,
    Wallet,
    WifiOff,
} from 'lucide-react';
import type { ReactNode } from 'react';

import TextLink from '@/components/TextLink';
import { describeDueOrder } from '@/lib/orders';
import { describeUncheckedDay } from '@/lib/paymentChecks';
import { describeAging, describeRunningOut, formatQuantity, formatRupiah } from '@/lib/products';
import { formatDuration } from '@/lib/reports';
import { formatStoreTime, SHIFT_LABELS } from '@/lib/shifts';
import type {
    AgingProduct,
    CustomerWithDebt,
    Order,
    Product,
    ProductStock,
    Sale,
    ShiftSummary,
    UncheckedDay,
} from '@/types';

interface Props {
    negativeStock: Product[];
    /** Products that run out sooner than Pengaturan allow, the soonest first. */
    runningOut: ProductStock[];
    /** Products whose stock is as old as the days they stay fresh, the oldest first. */
    aging: AgingProduct[];
    salesToReview: Sale[];
    /** Shifts closed without counting the drawer. */
    uncountedShifts: ShiftSummary[];
    /** Shifts that wait for pemilik before they're paid: offline ones, and overtime nobody answered. */
    shiftsToReview: ShiftSummary[];
    /** Customers with bon unpaid longer than Pengaturan allow, longest first. */
    overdueCustomers: CustomerWithDebt[];
    /** Waiting orders due today or late, the longest late first. */
    ordersDue: Order[];
    /** Store days with QRIS or transfers nobody found in the account two days on, the oldest first. */
    uncheckedPayments: UncheckedDay[];
    today: string;
}

export default function ToCheck(props: Props) {
    const { negativeStock, runningOut, aging, salesToReview, uncountedShifts, shiftsToReview, overdueCustomers } =
        props;
    const { ordersDue, uncheckedPayments, today } = props;
    const count =
        negativeStock.length +
        runningOut.length +
        aging.length +
        salesToReview.length +
        uncountedShifts.length +
        shiftsToReview.length +
        overdueCustomers.length +
        ordersDue.length +
        uncheckedPayments.length;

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
                    {runningOut.map((product) => (
                        <CheckItem
                            key={`running-out-${product.id}`}
                            icon={PackageMinus}
                            href="/stock-entries/create"
                            action="Catat stok masuk"
                        >
                            {describeRunningOut({ ...product, days_left: product.days_left ?? 0 })}
                        </CheckItem>
                    ))}
                    {aging.map((product) => (
                        <CheckItem key={`aging-${product.id}`} icon={Hourglass} href="/prices" action="Ubah harga">
                            {describeAging(product)}
                        </CheckItem>
                    ))}
                    {salesToReview.map((sale) => (
                        <CheckItem
                            key={`sale-${sale.id}`}
                            icon={WifiOff}
                            href={`/sales/${sale.id}`}
                            action="Buka struk"
                        >
                            Transaksi offline {sale.number} perlu dicek
                        </CheckItem>
                    ))}
                    {shiftsToReview.map((shift) =>
                        shift.needs_review ? (
                            <CheckItem
                                key={`offline-shift-${shift.id}`}
                                icon={WifiOff}
                                href={`/shifts/${shift.id}`}
                                action="Cek shift"
                            >
                                {SHIFT_LABELS[shift.kind]} offline {shift.cashier}, {formatStoreTime(shift.opened_at)},
                                dicek dulu sebelum dibayar
                            </CheckItem>
                        ) : (
                            <CheckItem
                                key={`overtime-${shift.id}`}
                                icon={Clock}
                                href={`/shifts/${shift.id}`}
                                action="Cek lembur"
                            >
                                Lembur {shift.cashier} {formatDuration(shift.overtime_minutes ?? 0)},{' '}
                                {SHIFT_LABELS[shift.kind]} {formatStoreTime(shift.opened_at)}, menunggu persetujuan
                            </CheckItem>
                        ),
                    )}
                    {uncountedShifts.map((shift) => (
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
                    {ordersDue.map((order) => (
                        <CheckItem
                            key={`order-${order.id}`}
                            icon={CalendarClock}
                            href={`/orders/${order.id}`}
                            action="Buka pesanan"
                        >
                            {describeDueOrder(order.customer_name, order.pickup_on, today)}
                        </CheckItem>
                    ))}
                    {uncheckedPayments.map((day) => (
                        <CheckItem
                            key={`payments-${day.date}`}
                            icon={ListChecks}
                            href={`/payment-checks?date=${day.date}`}
                            action="Cek pembayaran"
                        >
                            {describeUncheckedDay(day)}
                        </CheckItem>
                    ))}
                    {overdueCustomers.map((customer) => (
                        <CheckItem
                            key={`customer-${customer.id}`}
                            icon={HandCoins}
                            href={`/customers/${customer.id}`}
                            action="Tagih"
                        >
                            Bon {customer.name} belum lunas {customer.debt_days} hari, sisa{' '}
                            {formatRupiah(customer.debt)}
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
