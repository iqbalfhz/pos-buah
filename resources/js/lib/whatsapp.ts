// Turns a receipt, a debt reminder, an order slip, an order for a supplier, or a report recap into a WhatsApp
// chat sent by hand. The number typed never reaches the server.
import { type Change, changeFrom, describeChange } from '@/lib/dashboard';
import { itemsTotal, orderSlipLines } from '@/lib/orders';
import { formatRupiah } from '@/lib/products';
import {
    amountBeforeDiscount,
    cartDiscountOf,
    formatItemPrice,
    formatRounding,
    isSplit,
    MONEY_OPTIONS,
    PAYMENT_LABELS,
    paymentParts,
    roundingOf,
} from '@/lib/sales';
import { formatKilograms, type OrderLine } from '@/lib/shopping';
import { formatStoreDay, formatStoreTime } from '@/lib/shifts';
import type {
    BonReceipt,
    CashierSales,
    CashOutEntry,
    Earnings,
    NetProfit,
    Order,
    OrderItem,
    Payments,
    ReceiptSale,
    SaleItem,
    Settings,
    UnpaidBon,
} from '@/types';

const INDONESIA = '62';
const WHATSAPP_CHAT = 'https://wa.me/';
const PHONE_SEPARATORS = /[\s().-]/g;
/** 0 or 62, then 8 to 12 digits that don't start with 0, like 0812 3456 7890. */
const INDONESIAN_PHONE = new RegExp(`^(?:\\+?${INDONESIA}|0)([1-9]\\d{7,11})$`);

export interface DebtReminder {
    customer: string;
    debt: number;
    unpaidBon: UnpaidBon[];
    settings: Settings;
    /** Now, in ms, for the date the debt is counted on. */
    today: number;
}

export interface ReceiptContent {
    sale: ReceiptSale;
    items: SaleItem[];
    itemsTotal: number;
    cashier: string;
    settings: Settings;
    bon?: BonReceipt | null;
}

export interface ReportRecap {
    store: string;
    /** Like "Senin, 21 Des 2026" or "1–31 Des 2026". */
    range: string;
    /** The period before, like "20 Des 2026". */
    before: string;
    total: Earnings;
    previousTotal: Earnings;
    payments: Payments;
    netProfit: NetProfit;
    cashOuts: CashOutEntry[];
    cashiers: CashierSales[];
}

export interface OrderSlip {
    order: Order;
    items: OrderItem[];
    cashier: string;
    settings: Settings;
}

/** The number as WhatsApp links want it, like 6281234567890, or `null` when it isn't an Indonesian number. */
export function whatsappNumber(typed: string): string | null {
    const match = INDONESIAN_PHONE.exec(typed.replace(PHONE_SEPARATORS, ''));

    return match ? `${INDONESIA}${match[1]}` : null;
}

export function whatsappLink(number: string, message: string): string {
    return `${WHATSAPP_CHAT}${number}?text=${encodeURIComponent(message)}`;
}

/** The printed receipt as a message. WhatsApp shows text between stars in bold. */
export function receiptText({ sale, items, itemsTotal, cashier, settings, bon }: ReceiptContent): string {
    const sections = [
        storeLines(settings),
        [`Struk ${sale.number}`, formatStoreTime(sale.created_at), `Kasir: ${cashier}`],
        items.flatMap(itemLines),
        [...billLines(sale, itemsTotal, cartDiscountOf(items)), ...paymentLines(sale, bon)],
        settings.receipt_footer ? [settings.receipt_footer] : [],
    ];

    return sections
        .filter((lines) => lines.length > 0)
        .map((lines) => lines.join('\n'))
        .join('\n\n');
}

/** The printed order slip as a message, for whoever ordered to keep. */
export function orderSlipText({ order, items, cashier, settings }: OrderSlip): string {
    const sections = [
        storeLines(settings),
        [`Bukti pesanan #${order.id}`, formatStoreTime(order.created_at), `Kasir: ${cashier}`],
        orderSlipLines(order),
        items.flatMap(itemLines),
        [...billLines(order, itemsTotal(items)), ...depositLines(order)],
        settings.receipt_footer ? [settings.receipt_footer] : [],
    ];

    return sections
        .filter((lines) => lines.length > 0)
        .map((lines) => lines.join('\n'))
        .join('\n\n');
}

/** What a customer still owes, for pemilik to remind them. */
export function debtReminderText({ customer, debt, unpaidBon, settings, today }: DebtReminder): string {
    const sections = [
        storeLines(settings),
        [`Halo ${customer},`, `berikut bon yang belum lunas per ${formatStoreDay(today)}:`],
        unpaidBon.flatMap(unpaidBonLines),
        [`*Sisa utang: ${formatRupiah(debt)}*`],
        ['Terima kasih.'],
    ];

    return sections.map((lines) => lines.join('\n')).join('\n\n');
}

/** Fruit to buy from `supplier`. Fruit without one goes to whoever pemilik pick, so it greets no name. */
export function orderText(store: string, supplier: string | null, lines: OrderLine[]): string {
    const sections = [
        [supplier ? `Halo ${supplier},` : 'Halo,', `pesanan dari ${store}:`],
        lines.map((line) => `- ${line.name} ${formatKilograms(line.kilograms)}`),
        ['Terima kasih.'],
    ];

    return sections.map((lines) => lines.join('\n')).join('\n\n');
}

/** A report's period in a few lines. What came to nothing, like no fruit thrown away, stays out. */
export function reportRecapText(recap: ReportRecap): string {
    const { total, previousTotal, before } = recap;
    const sections = [
        [`*Rekap ${recap.store}*`, recap.range],
        [
            `Penjualan: *${formatRupiah(total.sales)}*`,
            changeLine(changeFrom(previousTotal.sales, total.sales), before),
            `Transaksi: ${total.transactions}`,
            changeLine(changeFrom(previousTotal.transactions, total.transactions), before),
            `Laba bersih: ${formatRupiah(recap.netProfit.net)}`,
        ],
        moneyInLines(recap.payments),
        drawerLines(recap),
    ];

    return sections
        .filter((lines) => lines.length > 0)
        .map((lines) => lines.join('\n'))
        .join('\n\n');
}

/** A chat without a number, so pemilik pick who gets the message in WhatsApp itself. */
export function whatsappShareLink(message: string): string {
    return `${WHATSAPP_CHAT}?text=${encodeURIComponent(message)}`;
}

function changeLine(change: Change, before: string): string {
    return change === null ? `Belum ada di ${before}` : `${describeChange(change)} ${before}`;
}

function moneyInLines(payments: Payments): string[] {
    const lines = [
        'Uang masuk',
        ...MONEY_OPTIONS.map(({ value, label }) => `${label}: ${formatRupiah(payments[value])}`),
    ];

    return payments.bon > 0 ? [...lines, `Bon baru, belum dibayar: ${formatRupiah(payments.bon)}`] : lines;
}

/** Money that left the drawer or the stock, and drawers that didn't match, added up over every cashier. */
function drawerLines({ total, cashOuts, cashiers }: ReportRecap): string[] {
    const cashOut = sumOf(
        cashOuts.filter((entry) => entry.cancelled_at === null),
        (entry) => entry.amount,
    );
    const short = sumOf(cashiers, (cashier) => cashier.cash_short);
    const over = sumOf(cashiers, (cashier) => cashier.cash_over);
    const uncounted = sumOf(cashiers, (cashier) => cashier.uncounted_shifts);
    const lines = [
        cashOut > 0 && `Kas keluar: ${formatRupiah(cashOut)}`,
        total.discarded > 0 && `Buah terbuang: ${formatRupiah(total.discarded)}`,
        short > 0 && `Laci kurang: ${formatRupiah(short)}`,
        over > 0 && `Laci lebih: ${formatRupiah(over)}`,
        uncounted > 0 && `Shift belum dihitung: ${uncounted}`,
    ];

    return lines.filter((line): line is string => line !== false);
}

function sumOf<T>(rows: T[], amount: (row: T) => number): number {
    return rows.reduce((sum, row) => sum + amount(row), 0);
}

function storeLines(settings: Settings): string[] {
    const lines = [
        `*${settings.business_name}*`,
        settings.address,
        settings.phone && `Telp/WA ${settings.phone}`,
        settings.social_media,
    ];

    return lines.filter((line): line is string => Boolean(line));
}

function itemLines(item: SaleItem): string[] {
    const lines = [item.product_name, `${formatItemPrice(item)} = ${formatRupiah(amountBeforeDiscount(item))}`];

    return item.discount > 0 ? [...lines, `Diskon: ${formatRupiah(-item.discount)}`] : lines;
}

/** `itemsTotal` is after the potongan. */
function billLines(
    bill: Pick<ReceiptSale, 'tax_percent' | 'tax' | 'total' | 'shipping_fee'>,
    itemsTotal: number,
    cartDiscount = 0,
): string[] {
    const shippingFee = bill.shipping_fee ?? 0;

    return [
        `Jumlah: ${formatRupiah(itemsTotal + cartDiscount)}`,
        ...(cartDiscount > 0 ? [`Potongan: ${formatRupiah(-cartDiscount)}`] : []),
        ...(bill.tax > 0 ? [`Pajak ${bill.tax_percent}%: ${formatRupiah(bill.tax)}`] : []),
        `Pembulatan: ${formatRounding(roundingOf(bill, itemsTotal))}`,
        ...(shippingFee > 0 ? [`Ongkir: ${formatRupiah(shippingFee)}`] : []),
        `*Total: ${formatRupiah(bill.total)}*`,
    ];
}

/** A pickup takes the order's deposit off first. One the deposit paid in full has nothing left to pay. */
function paymentLines(sale: ReceiptSale, bon: BonReceipt | null | undefined): string[] {
    const deposit = sale.deposit ?? 0;
    const depositLines = deposit > 0 ? [`DP pesanan: ${formatRupiah(-deposit)}`] : [];
    if (deposit > 0 && deposit === sale.total) {
        return depositLines;
    }

    return [
        ...depositLines,
        ...paymentParts(sale).map((part) => `${PAYMENT_LABELS[part.method]}: ${formatRupiah(part.amount)}`),
        ...settlementLines(sale, bon),
    ];
}

function depositLines(order: Order): string[] {
    const label = order.is_delivery ? 'Tagih saat diantar' : 'Sisa saat diambil';
    const rest = `*${label}: ${formatRupiah(order.total - order.deposit)}*`;

    return order.deposit_method
        ? [`DP (${PAYMENT_LABELS[order.deposit_method]}): ${formatRupiah(order.deposit)}`, rest]
        : [rest];
}

function unpaidBonLines(bon: UnpaidBon): string[] {
    const paidPart = bon.remaining < bon.total ? ` (sisa ${formatRupiah(bon.remaining)})` : '';

    return [`${formatStoreDay(bon.created_at)} · ${bon.number}`, `${formatRupiah(bon.total)}${paidPart}`];
}

/** A bon names who owes it where other sales give the change. A split payment has none. */
function settlementLines(sale: ReceiptSale, bon: BonReceipt | null | undefined): string[] {
    if (bon) {
        return [`Pelanggan: ${bon.customer}`, `Sisa utang: ${formatRupiah(bon.debt)}`];
    }
    if (isSplit(sale)) {
        return [];
    }

    return [`Kembalian: ${formatRupiah(sale.change_amount)}`];
}
