import { Link } from '@inertiajs/react';
import { Plus } from 'lucide-react';

import Badge from '@/components/Badge';
import ButtonLink from '@/components/ButtonLink';
import DataTable from '@/components/DataTable';
import EmptyState from '@/components/EmptyState';
import LinkPills from '@/components/LinkPills';
import PageHeader from '@/components/PageHeader';
import AppLayout from '@/layouts/AppLayout';
import { formatPickupDay, ORDER_STATUS_LABELS, pickupTiming } from '@/lib/orders';
import { formatRupiah } from '@/lib/products';
import { formatStoreTime } from '@/lib/shifts';
import type { ListedOrder, OrderStatus } from '@/types';

const WIDE_ONLY = 'hidden sm:table-cell';

const DATE_HEADERS: Record<OrderStatus, string> = {
    menunggu: 'Jadwal',
    diambil: 'Selesai',
    dibatalkan: 'Dibatalkan',
};

const EMPTY_LISTS: Record<OrderStatus, string> = {
    menunggu: 'Tidak ada pesanan yang menunggu.',
    diambil: 'Belum ada pesanan yang selesai.',
    dibatalkan: 'Belum ada pesanan yang dibatalkan.',
};

interface Props {
    /** Which orders are listed. Not `status`, which is the shared prop for messages. */
    showing: OrderStatus;
    /** Waiting ones by pickup day. The newest 50 of the others, the latest first. */
    orders: ListedOrder[];
    today: string;
}

export default function OrdersIndex({ showing, orders, today }: Props) {
    return (
        <AppLayout title="Pesanan" wide>
            <PageHeader
                title="Pesanan"
                description="Parsel dan buah yang dipesan untuk diambil atau diantar nanti. DP masuk hari diterima, penjualannya tercatat saat diambil atau diantar."
                actions={
                    <ButtonLink href="/orders/create" icon={Plus}>
                        Catat pesanan
                    </ButtonLink>
                }
            />

            <div className="mb-4 flex">
                <LinkPills
                    label="Status pesanan"
                    options={(Object.keys(ORDER_STATUS_LABELS) as OrderStatus[]).map((option) => ({
                        href: option === 'menunggu' ? '/orders' : `/orders?status=${option}`,
                        label: ORDER_STATUS_LABELS[option],
                        isCurrent: option === showing,
                    }))}
                />
            </div>

            {orders.length === 0 ? (
                <EmptyState>{EMPTY_LISTS[showing]}</EmptyState>
            ) : (
                <DataTable>
                    <thead>
                        <tr>
                            <th>Pemesan</th>
                            <th className={WIDE_ONLY}>{DATE_HEADERS[showing]}</th>
                            <th className={`${WIDE_ONLY} text-right`}>DP</th>
                            <th className="text-right">Total</th>
                        </tr>
                    </thead>
                    <tbody>
                        {orders.map((order) => (
                            <OrderRow key={order.id} order={order} showing={showing} today={today} />
                        ))}
                    </tbody>
                </DataTable>
            )}
        </AppLayout>
    );
}

function OrderRow({ order, showing, today }: { order: ListedOrder; showing: OrderStatus; today: string }) {
    const timing = showing === 'menunggu' ? pickupTiming(order.pickup_on, today) : null;
    const day = dayOf(order);
    // A cancelled order says what became of its deposit, like "Rp100.000 hangus".
    const deposit = [formatRupiah(order.deposit), order.deposit_outcome].filter(Boolean).join(' ');

    return (
        <tr>
            <td className="whitespace-normal">
                <span className="flex flex-wrap items-center gap-2">
                    <Link href={`/orders/${order.id}`} className="font-medium text-pine hover:underline">
                        {order.customer_name}
                    </Link>
                    {order.is_delivery && <Badge>Diantar</Badge>}
                    {timing && <Badge tone={timing.isLate ? 'danger' : 'good'}>{timing.label}</Badge>}
                </span>
                <span className="block text-ink/60 sm:hidden">
                    {day} · {order.deposit > 0 ? `DP ${deposit}` : 'tanpa DP'}
                </span>
            </td>
            <td className={WIDE_ONLY}>{day}</td>
            <td className={`${WIDE_ONLY} text-right`}>{order.deposit > 0 ? deposit : '—'}</td>
            <td className="text-right">{formatRupiah(order.total)}</td>
        </tr>
    );
}

/** When it was picked up or cancelled, or for a waiting order the day it's due, and a delivery's time. */
function dayOf(order: ListedOrder): string {
    if (order.picked_up_at) {
        return formatStoreTime(order.picked_up_at);
    }
    if (order.cancelled_at) {
        return formatStoreTime(order.cancelled_at);
    }

    return [formatPickupDay(order.pickup_on), order.delivery_time].filter(Boolean).join(', ');
}
