// The cashier screen tells the customer screen, a second window in the same browser, what to show. Both
// talk over a BroadcastChannel, so it keeps working without internet. Costs and customers never go out.
import { useEffect, useRef } from 'react';

import { type CartLine, type PricedCart } from '@/lib/pricing';
import { formatQuantity, formatRupiah, PRICE_UNITS } from '@/lib/products';
import type { PaymentMethod, ReceiptSale } from '@/types';

const CHANNEL = 'customer-display';
export const CUSTOMER_DISPLAY_URL = '/customer-display';

export type DisplayLine = {
    name: string;
    /** Like "1,5 kg", or empty while the cashier types it. */
    quantity: string;
    /** Like "Rp16.000/kg". */
    price: string;
    isMarkdown: boolean;
    discount: number;
    subtotal: number;
};

/** `itemsTotal` is after the potongan `cartDiscount`, which the lines leave out. */
type CartMessage = {
    kind: 'cart';
    lines: DisplayLine[];
    cartDiscount: number;
    itemsTotal: number;
    tax: number;
    total: number;
};
/** `cashPart` is the cash of a split payment, the rest going by `method`. */
type PaidMessage = { kind: 'paid'; due: number; method: PaymentMethod; paid: number; change: number; cashPart: number };

/** `hello` comes from a customer screen that just opened, asking for the cart. */
export type DisplayMessage = CartMessage | PaidMessage | { kind: 'hello' };
export type DisplayScreen = CartMessage | PaidMessage | { kind: 'idle' };

export function cartMessage(lines: CartLine[], cart: PricedCart): CartMessage {
    return {
        kind: 'cart',
        lines: lines.map(({ product, quantity, discount }, index) => ({
            name: product.name,
            quantity: quantity > 0 ? formatQuantity(product.sell_by, quantity) : '',
            price: `${formatRupiah(cart.lines[index].price)}/${PRICE_UNITS[product.sell_by]}`,
            isMarkdown: cart.lines[index].isMarkdown,
            discount,
            subtotal: cart.lines[index].subtotal,
        })),
        cartDiscount: cart.cartDiscount,
        itemsTotal: cart.itemsTotal,
        tax: cart.tax,
        total: cart.total,
    };
}

/** What a sale that was just saved asked for now. An order's deposit was paid before. */
export function paidMessage(sale: ReceiptSale): PaidMessage {
    return {
        kind: 'paid',
        due: sale.total - (sale.deposit ?? 0),
        method: sale.payment_method,
        paid: sale.paid_amount,
        change: sale.change_amount,
        cashPart: sale.cash_part ?? 0,
    };
}

/** The change stays on screen while the cashier starts the next sale, until its first fruit. */
export function nextScreen(screen: DisplayScreen, message: DisplayMessage): DisplayScreen {
    if (message.kind === 'hello') {
        return screen;
    }
    if (message.kind === 'cart' && message.lines.length === 0) {
        return screen.kind === 'paid' ? screen : { kind: 'idle' };
    }

    return message;
}

export function showOnCustomerDisplay(message: DisplayMessage): void {
    const channel = new BroadcastChannel(CHANNEL);
    channel.postMessage(message);
    channel.close();
}

/** Keeps the customer screen on `cart`, also one opened after it. */
export function usePublishedCart(cart: CartMessage): void {
    const latest = useRef(cart);
    const shown = JSON.stringify(cart);

    // The cart is rebuilt on every render, so only a change the customer would see sends it again.
    useEffect(() => {
        latest.current = JSON.parse(shown) as CartMessage;
        showOnCustomerDisplay(latest.current);
    }, [shown]);

    useEffect(
        () =>
            onCustomerDisplayMessage((message) => {
                if (message.kind === 'hello') {
                    showOnCustomerDisplay(latest.current);
                }
            }),
        [],
    );
}

/** Calls `listener` for each message, until the returned function stops it. */
export function onCustomerDisplayMessage(listener: (message: DisplayMessage) => void): () => void {
    const channel = new BroadcastChannel(CHANNEL);
    channel.onmessage = (event: MessageEvent<DisplayMessage>) => listener(event.data);

    return () => channel.close();
}
