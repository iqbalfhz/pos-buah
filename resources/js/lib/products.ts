import type { ProductOption, SellBy } from '@/types';

export const GRAMS_PER_KG = 1000;
/** The largest amount the server can store. */
export const MAX_RUPIAH = 2 ** 32 - 1;

const numberFormat = new Intl.NumberFormat('id-ID');

export const SELL_BY_LABELS: Record<SellBy, string> = {
    berat: 'Ditimbang',
    paket: 'Paket',
};

export const PRICE_UNITS: Record<SellBy, string> = {
    berat: 'kg',
    paket: 'paket',
};

export const QUANTITY_UNITS: Record<SellBy, string> = {
    berat: 'gram',
    paket: 'paket',
};

export function quantityUnit(product: ProductOption | undefined): string {
    return product ? QUANTITY_UNITS[product.sell_by] : 'gram atau paket';
}

export function formatRupiah(amount: number): string {
    const sign = amount < 0 ? '−' : '';

    return `${sign}Rp${numberFormat.format(Math.abs(amount))}`;
}

export function formatKg(gram: number): string {
    return `${numberFormat.format(gram / GRAMS_PER_KG)} kg`;
}

export function formatQuantity(sellBy: SellBy, quantity: number): string {
    return sellBy === 'berat' ? formatKg(quantity) : `${numberFormat.format(quantity)} paket`;
}
