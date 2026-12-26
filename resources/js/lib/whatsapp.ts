// Turns a receipt, a debt reminder, or an order for a supplier into a WhatsApp chat sent by hand. The
// number typed never reaches the server.
import { formatRupiah } from '@/lib/products';
import { amountBeforeDiscount, formatItemPrice, formatRounding, PAYMENT_LABELS, roundingOf } from '@/lib/sales';
import { formatKilograms, type OrderLine } from '@/lib/shopping';
import { formatStoreDay, formatStoreTime } from '@/lib/shifts';
import type { BonReceipt, ReceiptSale, SaleItem, Settings, UnpaidBon } from '@/types';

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
        [...totalLines(sale, itemsTotal), ...settlementLines(sale, bon)],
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

function totalLines(sale: ReceiptSale, itemsTotal: number): string[] {
    return [
        `Jumlah: ${formatRupiah(itemsTotal)}`,
        ...(sale.tax > 0 ? [`Pajak ${sale.tax_percent}%: ${formatRupiah(sale.tax)}`] : []),
        `Pembulatan: ${formatRounding(roundingOf(sale, itemsTotal))}`,
        `*Total: ${formatRupiah(sale.total)}*`,
        `${PAYMENT_LABELS[sale.payment_method]}: ${formatRupiah(sale.paid_amount)}`,
    ];
}

function unpaidBonLines(bon: UnpaidBon): string[] {
    const paidPart = bon.remaining < bon.total ? ` (sisa ${formatRupiah(bon.remaining)})` : '';

    return [`${formatStoreDay(bon.created_at)} · ${bon.number}`, `${formatRupiah(bon.total)}${paidPart}`];
}

/** A bon names who owes it where other sales give the change. */
function settlementLines(sale: ReceiptSale, bon: BonReceipt | null | undefined): string[] {
    if (bon) {
        return [`Pelanggan: ${bon.customer}`, `Sisa utang: ${formatRupiah(bon.debt)}`];
    }

    return [`Kembalian: ${formatRupiah(sale.change_amount)}`];
}
