// Carts the cashier sets aside on this PC for a customer still choosing, to serve the next one meanwhile.
// They stay in this browser only, so holding works without internet too.
import { useState } from 'react';

import { storeDay } from '@/lib/receipts';
import type { CashierProduct } from '@/types';

const STORAGE_KEY = 'held-carts';

/** A cart line as the cashier typed it, quantity and discount still text. */
export type CartDraftLine = { product: CashierProduct; quantity: string; discount: string };

type HeldLine = { product_id: number; product_name: string; quantity: string; discount: string };

export type HeldCart = {
    id: string;
    /** Like "Ibu kerudung biru". Empty when the cashier left it. */
    name: string;
    held_at: string;
    lines: HeldLine[];
    /** The potongan per struk as typed. Carts held before it have none. */
    cart_discount?: string;
};

export function holdCart(lines: CartDraftLine[], name: string, now: Date, cartDiscount = ''): HeldCart {
    return {
        id: crypto.randomUUID(),
        name: name.trim(),
        held_at: now.toISOString(),
        cart_discount: cartDiscount,
        lines: lines.map(({ product, quantity, discount }) => ({
            product_id: product.id,
            product_name: product.name,
            quantity,
            discount,
        })),
    };
}

/** Prices change every day, so carts held on an earlier store day are dropped. */
export function heldToday(carts: HeldCart[], now: Date): HeldCart[] {
    const today = storeDay(now);

    return carts.filter((cart) => storeDay(new Date(cart.held_at)) === today);
}

/** The cart's lines with today's products, and the names of those no longer for sale. */
export function restoreLines(
    cart: HeldCart,
    products: CashierProduct[],
): { lines: CartDraftLine[]; dropped: string[] } {
    const lines: CartDraftLine[] = [];
    const dropped: string[] = [];
    for (const line of cart.lines) {
        const product = products.find((candidate) => candidate.id === line.product_id);
        if (product) {
            lines.push({ product, quantity: line.quantity, discount: line.discount });
        } else {
            dropped.push(line.product_name);
        }
    }

    return { lines, dropped };
}

/** Today's held carts on this PC, saved again whenever they change. */
export function useHeldCarts(): [HeldCart[], (carts: HeldCart[]) => void] {
    const [carts, setCarts] = useState(() => heldToday(readHeldCarts(), new Date()));

    function save(next: HeldCart[]) {
        window.localStorage.setItem(STORAGE_KEY, JSON.stringify(next));
        setCarts(next);
    }

    return [carts, save];
}

function readHeldCarts(): HeldCart[] {
    return JSON.parse(window.localStorage.getItem(STORAGE_KEY) ?? '[]') as HeldCart[];
}
