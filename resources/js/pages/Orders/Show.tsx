import { Form, usePage } from '@inertiajs/react';
import { Printer } from 'lucide-react';
import { type ReactNode, useState } from 'react';

import Badge from '@/components/Badge';
import ButtonLink from '@/components/ButtonLink';
import { CashPayment } from '@/components/Cashier';
import DrawerSource from '@/components/DrawerSource';
import Field from '@/components/Field';
import PageHeader from '@/components/PageHeader';
import Panel from '@/components/Panel';
import RadioPills from '@/components/RadioPills';
import {
    CancelMark,
    ReceiptBill,
    ReceiptDesk,
    ReceiptItems,
    ReceiptPaper,
    ReceiptRow,
    ReceiptTotal,
} from '@/components/Receipt';
import SubmitButton from '@/components/SubmitButton';
import WhatsAppSend from '@/components/WhatsAppSend';
import AppLayout from '@/layouts/AppLayout';
import { buttonClass } from '@/lib/buttons';
import { formatPickupDay, handoverOf, itemsTotal, orderSlipLines } from '@/lib/orders';
import { usePrintWhenSaved } from '@/lib/print';
import { formatRupiah } from '@/lib/products';
import { MONEY_OPTIONS, PAYMENT_LABELS } from '@/lib/sales';
import { formatStoreTime } from '@/lib/shifts';
import { orderSlipText } from '@/lib/whatsapp';
import type {
    Cancelling,
    DepositOutcome,
    Drawer,
    Order,
    OrderItem,
    PaymentMethod,
    Sale,
    Settings,
    SharedProps,
} from '@/types';

const OUTCOME_OPTIONS: { value: DepositOutcome; label: string }[] = [
    { value: 'dikembalikan', label: 'Dikembalikan' },
    { value: 'hangus', label: 'Hangus' },
];

interface Props {
    order: Order;
    items: OrderItem[];
    /** The sale it became, once picked up. `null` for karyawan who didn't sell it, as they open only their own. */
    pickup: Sale | null;
    taken_by: string;
    cancelling: Cancelling | null;
    /** Neither picked up nor cancelled. */
    is_waiting: boolean;
    can_cancel: boolean;
    /** For pemilik to pay a deposit back from. `null` while no shift is running, and for karyawan. */
    drawer: Drawer | null;
    settings: Settings;
}

export default function OrdersShow(props: Props) {
    const { order, items, pickup, taken_by, cancelling, is_waiting, can_cancel, drawer, settings } = props;
    usePrintWhenSaved();

    return (
        <AppLayout title={`Pesanan ${order.customer_name}`}>
            <PageHeader
                title={order.customer_name}
                description={
                    <span className="flex flex-wrap items-center gap-x-3 gap-y-1">
                        {order.is_delivery ? 'Antar' : 'Ambil'} {formatPickupDay(order.pickup_on)}, dicatat {taken_by}
                        <StatusBadge order={order} isWaiting={is_waiting} />
                    </span>
                }
                back={{ href: '/orders', label: 'Pesanan' }}
            />

            <div className="flex flex-wrap items-start gap-x-12 gap-y-8">
                <ReceiptDesk>
                    <OrderSlip order={order} items={items} takenBy={taken_by} settings={settings}>
                        {cancelling && order.cancelled_at && (
                            <CancelMark at={order.cancelled_at} by={cancelling.by} reason={cancelling.reason} />
                        )}
                    </OrderSlip>
                </ReceiptDesk>

                <div className="flex w-full max-w-sm flex-col gap-8 print:hidden">
                    <div className="flex flex-col gap-3">
                        <button type="button" onClick={() => window.print()} className={buttonClass('secondary')}>
                            <Printer size={16} aria-hidden />
                            Cetak bukti
                        </button>
                        {pickup && (
                            <ButtonLink href={`/sales/${pickup.id}`} variant="secondary">
                                Struk {pickup.number}
                            </ButtonLink>
                        )}
                        {is_waiting && (
                            <WhatsAppSend
                                label="WhatsApp pemesan"
                                name="customer_phone"
                                defaultPhone={order.phone ?? ''}
                                button="Kirim bukti"
                                message={orderSlipText({ order, items, cashier: taken_by, settings })}
                                className="mt-3 border-t border-ink/10 pt-5"
                            />
                        )}
                    </div>
                    {is_waiting && <PickupForm order={order} />}
                    {can_cancel && <CancelForm order={order} drawer={drawer} />}
                </div>
            </div>
        </AppLayout>
    );
}

function StatusBadge({ order, isWaiting }: { order: Order; isWaiting: boolean }) {
    if (order.cancelled_at) {
        return <Badge tone="danger">Dibatalkan</Badge>;
    }

    return isWaiting ? <Badge>Menunggu</Badge> : <Badge tone="good">{order.is_delivery ? 'Diantar' : 'Diambil'}</Badge>;
}

interface SlipProps {
    order: Order;
    items: OrderItem[];
    takenBy: string;
    settings: Settings;
    /** Printed between the header and the items, like the cancel mark. */
    children?: ReactNode;
}

/** The order on receipt paper, for whoever ordered to keep until they pick it up, or for the courier. */
function OrderSlip({ order, items, takenBy, settings, children }: SlipProps) {
    return (
        <ReceiptPaper
            settings={settings}
            heading={
                <>
                    <p className="tabular-nums">Bukti pesanan #{order.id}</p>
                    <p>{formatStoreTime(order.created_at)}</p>
                    <p>Kasir: {takenBy}</p>
                </>
            }
        >
            {children}

            <div className="mt-2 break-words">
                {orderSlipLines(order).map((line) => (
                    <p key={line}>{line}</p>
                ))}
            </div>

            <ReceiptItems items={items} />

            <div className="mt-1.5">
                <ReceiptBill bill={order} itemsTotal={itemsTotal(items)} />
                {order.deposit_method && (
                    <ReceiptRow label={`DP ${PAYMENT_LABELS[order.deposit_method]}`}>
                        {formatRupiah(order.deposit)}
                    </ReceiptRow>
                )}
                <ReceiptTotal label={order.is_delivery ? 'Tagih' : 'Sisa bayar'}>
                    {formatRupiah(order.total - order.deposit)}
                </ReceiptTotal>
            </div>
        </ReceiptPaper>
    );
}

/** Sells the order to whoever picks it up, or once the courier has brought it, in the cashier's open shift. */
function PickupForm({ order }: { order: Order }) {
    const { shift } = usePage<SharedProps>().props;
    const [method, setMethod] = useState<Exclude<PaymentMethod, 'bon'> | ''>('');
    const [paidAmount, setPaidAmount] = useState('');
    const rest = order.total - order.deposit;
    const handover = handoverOf(order);
    const title = order.is_delivery ? 'Sudah diantar' : 'Diambil';

    if (!shift) {
        return (
            <Panel title={title}>
                <p className="mt-2 text-sm text-ink/60">
                    Buka shift dulu untuk mencatat pesanan {handover}, karena penjualannya masuk shift Anda.
                </p>
            </Panel>
        );
    }

    return (
        <Panel title={title}>
            <Form action={`/orders/${order.id}/pickups`} method="post" className="mt-2 flex flex-col gap-5">
                {({ errors, processing }) => (
                    <>
                        <p className="text-sm text-ink/60">
                            {rest > 0
                                ? `Pemesan membayar sisanya ${formatRupiah(rest)}.`
                                : 'Sudah lunas lewat DP, tidak ada yang dibayar lagi.'}{' '}
                            Stok berkurang dan struknya tercetak.
                        </p>
                        {rest > 0 && (
                            <RadioPills
                                legend="Bayar dengan"
                                name="payment_method"
                                options={MONEY_OPTIONS}
                                value={method}
                                onChange={setMethod}
                                error={errors.payment_method}
                            />
                        )}
                        {rest > 0 && method === 'cash' && (
                            <CashPayment
                                total={rest}
                                paidAmount={paidAmount}
                                onChange={setPaidAmount}
                                error={errors.paid_amount}
                            />
                        )}
                        {errors.order && <p className="text-sm text-brick">{errors.order}</p>}
                        <SubmitButton processing={processing}>
                            {order.is_delivery ? 'Catat sudah diantar' : 'Catat diambil'}
                        </SubmitButton>
                    </>
                )}
            </Form>
        </Panel>
    );
}

function CancelForm({ order, drawer }: { order: Order; drawer: Drawer | null }) {
    const [outcome, setOutcome] = useState<DepositOutcome | ''>('');

    return (
        <Panel title="Batalkan pesanan">
            <Form action={`/orders/${order.id}/cancellations`} method="post" className="mt-2 flex flex-col gap-5">
                {({ errors, processing }) => (
                    <>
                        <p className="text-sm text-ink/60">Pembatalan tidak bisa diurungkan.</p>
                        <Field label="Alasan" name="reason" maxLength={255} error={errors.reason} required />
                        {order.deposit > 0 && (
                            <RadioPills
                                legend={`DP ${formatRupiah(order.deposit)}`}
                                name="deposit_outcome"
                                options={OUTCOME_OPTIONS}
                                value={outcome}
                                onChange={setOutcome}
                                hint={outcome === 'hangus' ? 'DP yang hangus menjadi laba hari ini.' : undefined}
                                error={errors.deposit_outcome}
                            />
                        )}
                        {outcome === 'dikembalikan' && <DrawerSource drawer={drawer} error={errors.from_drawer} />}
                        {errors.order && <p className="text-sm text-brick">{errors.order}</p>}
                        <SubmitButton processing={processing} busyLabel="Membatalkan..." variant="danger">
                            Batalkan pesanan
                        </SubmitButton>
                    </>
                )}
            </Form>
        </Panel>
    );
}
