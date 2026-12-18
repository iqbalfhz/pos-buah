import type { SellBy } from '@/types';

const GRAMS_PER_KG = 1000;

const numberFormat = new Intl.NumberFormat('id-ID');

export const SELL_BY_LABELS: Record<SellBy, string> = {
    berat: 'Ditimbang',
    paket: 'Paket',
};

export const PRICE_UNITS: Record<SellBy, string> = {
    berat: 'kg',
    paket: 'paket',
};

export function formatRupiah(amount: number): string {
    return `Rp${numberFormat.format(amount)}`;
}

export function formatKg(gram: number): string {
    return `${numberFormat.format(gram / GRAMS_PER_KG)} kg`;
}
