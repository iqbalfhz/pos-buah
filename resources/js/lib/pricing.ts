// Mirrors the server's pricing (src/models/product.rs and sale.rs) so the cashier sees the total
// before saving. The server still prices every sale itself, and its numbers go on the receipt.
import { GRAMS_PER_KG } from '@/lib/products';
import type { CashierProduct } from '@/types';

const TOTAL_ROUNDING = 500;

export interface CartLine {
    product: CashierProduct;
    quantity: number;
    /** Taken off the whole line, in rupiah. */
    discount: number;
}

export interface PricedLine {
    price: number;
    isWholesale: boolean;
    isMarkdown: boolean;
    fullPrice: number;
    subtotal: number;
}

export interface PricedCart {
    lines: PricedLine[];
    fullPrice: number;
    discount: number;
    itemsTotal: number;
    tax: number;
    total: number;
}

export function priceCart(lines: CartLine[], taxPercent: number): PricedCart {
    const quantities = quantitiesByProduct(lines);
    const priced = lines.map(({ product, quantity, discount }) => {
        const price = priceFor(product, quantities.get(product.id) ?? 0);
        const fullPrice = lineFullPrice(product, price, quantity);
        const isMarkdown = price === product.markdown_price;

        return {
            price,
            isWholesale: !isMarkdown && price !== product.price,
            isMarkdown,
            fullPrice,
            subtotal: Math.max(0, fullPrice - discount),
        };
    });
    const itemsTotal = sum(priced.map((line) => line.subtotal));
    const tax = Math.floor((itemsTotal * taxPercent) / 100);

    return {
        lines: priced,
        fullPrice: sum(priced.map((line) => line.fullPrice)),
        discount: sum(lines.map((line) => line.discount)),
        itemsTotal,
        tax,
        total: roundTotal(itemsTotal + tax),
    };
}

/** Today's obral, where it is cheaper than the usual price. */
function priceFor(product: CashierProduct, quantityInSale: number): number {
    const usual = usualPriceFor(product, quantityInSale);

    return product.markdown_price === null ? usual : Math.min(product.markdown_price, usual);
}

/** Wholesale applies once one sale holds the minimum weight of this fruit. */
function usualPriceFor(product: CashierProduct, quantityInSale: number): number {
    const { wholesale_price, wholesale_min_gram } = product;

    if (wholesale_price !== null && wholesale_min_gram !== null && quantityInSale >= wholesale_min_gram) {
        return wholesale_price;
    }

    return product.price;
}

/** Obral ends with the store day it was set on, also on a screen this PC kept from that day. */
export function withoutPastMarkdowns(products: CashierProduct[], screenDay: string, today: string): CashierProduct[] {
    return screenDay === today ? products : products.map((product) => ({ ...product, markdown_price: null }));
}

/** Weighed fruit is priced per kg, dropping fractions of a rupiah. */
export function lineFullPrice(product: Pick<CashierProduct, 'sell_by'>, price: number, quantity: number): number {
    return product.sell_by === 'berat' ? Math.floor((price * quantity) / GRAMS_PER_KG) : price * quantity;
}

/** Nearest Rp500, with exactly halfway rounding down. */
export function roundTotal(amount: number): number {
    const remainder = amount % TOTAL_ROUNDING;

    return remainder > TOTAL_ROUNDING / 2 ? amount - remainder + TOTAL_ROUNDING : amount - remainder;
}

function sum(amounts: number[]): number {
    return amounts.reduce((total, amount) => total + amount, 0);
}

function quantitiesByProduct(lines: CartLine[]): Map<number, number> {
    const quantities = new Map<number, number>();

    for (const { product, quantity } of lines) {
        quantities.set(product.id, (quantities.get(product.id) ?? 0) + quantity);
    }

    return quantities;
}
