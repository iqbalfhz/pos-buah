// Mirrors the server's pricing (src/models/product.rs and sale.rs) so the cashier sees the total
// before saving. The server still prices every sale itself, and its numbers go on the receipt.
import { GRAMS_PER_KG } from '@/lib/products';
import type { CashierProduct } from '@/types';

const TOTAL_ROUNDING = 500;

export interface CartLine {
    product: CashierProduct;
    quantity: number;
}

export interface PricedLine {
    price: number;
    isWholesale: boolean;
    subtotal: number;
}

export interface PricedCart {
    lines: PricedLine[];
    itemsTotal: number;
    total: number;
}

export function priceCart(lines: CartLine[]): PricedCart {
    const quantities = quantitiesByProduct(lines);
    const priced = lines.map(({ product, quantity }) => {
        const price = priceFor(product, quantities.get(product.id) ?? 0);

        return { price, isWholesale: price !== product.price, subtotal: lineSubtotal(product, price, quantity) };
    });
    const itemsTotal = priced.reduce((sum, line) => sum + line.subtotal, 0);

    return { lines: priced, itemsTotal, total: roundTotal(itemsTotal) };
}

/** Wholesale applies once one sale holds the minimum weight of this fruit. */
function priceFor(product: CashierProduct, quantityInSale: number): number {
    const { wholesale_price, wholesale_min_gram } = product;

    if (wholesale_price !== null && wholesale_min_gram !== null && quantityInSale >= wholesale_min_gram) {
        return wholesale_price;
    }

    return product.price;
}

/** Weighed fruit is priced per kg, dropping fractions of a rupiah. */
function lineSubtotal(product: CashierProduct, price: number, quantity: number): number {
    return product.sell_by === 'berat' ? Math.floor((price * quantity) / GRAMS_PER_KG) : price * quantity;
}

/** Nearest Rp500, with exactly halfway rounding down. */
export function roundTotal(amount: number): number {
    const remainder = amount % TOTAL_ROUNDING;

    return remainder > TOTAL_ROUNDING / 2 ? amount - remainder + TOTAL_ROUNDING : amount - remainder;
}

function quantitiesByProduct(lines: CartLine[]): Map<number, number> {
    const quantities = new Map<number, number>();

    for (const { product, quantity } of lines) {
        quantities.set(product.id, (quantities.get(product.id) ?? 0) + quantity);
    }

    return quantities;
}
