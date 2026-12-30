import type { AgingProduct, PackedFruit, Product, ProductOption, ProductStock, SellBy, StockAge } from '@/types';

export const GRAMS_PER_KG = 1000;
/** The largest amount the server can store. */
export const MAX_RUPIAH = 2 ** 32 - 1;

const numberFormat = new Intl.NumberFormat('id-ID');
// A true minus sign, as wide as a plus, rather than the hyphen that number formatting writes.
const MINUS_SIGN = '−';
const NO_BREAK_SPACE = '\u00a0';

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

// How many stock units the average cost is for, as in the server's `SellBy::units_per_price`.
const UNITS_PER_COST: Record<SellBy, number> = {
    berat: GRAMS_PER_KG,
    paket: 1,
};

export function quantityUnit(product: ProductOption | undefined): string {
    return product ? QUANTITY_UNITS[product.sell_by] : 'gram atau paket';
}

export function formatRupiah(amount: number): string {
    const sign = amount < 0 ? MINUS_SIGN : '';

    return `${sign}Rp${numberFormat.format(Math.abs(amount))}`;
}

export function formatKg(gram: number): string {
    return `${numberFormat.format(gram / GRAMS_PER_KG)} kg`;
}

/** Like "Rp28.000/kg mulai 5 kg". */
export function describeWholesale(price: number | null, minGram: number | null): string {
    if (price === null || minGram === null) {
        return 'Tidak ada';
    }

    return `${formatRupiah(price)}/kg mulai ${formatKg(minGram)}`;
}

export function formatQuantity(sellBy: SellBy, quantity: number): string {
    const sign = quantity < 0 ? MINUS_SIGN : '';
    const magnitude = Math.abs(quantity);

    return sign + (sellBy === 'berat' ? formatKg(magnitude) : `${numberFormat.format(magnitude)} paket`);
}

/** Rupiah value of a stock change at the average cost, keeping its sign, like the server's `Product::cost_of`. */
export function stockValue(product: Pick<Product, 'sell_by' | 'avg_cost'>, quantity: number): number {
    const units = UNITS_PER_COST[product.sell_by];
    const magnitude = Math.floor((product.avg_cost * Math.abs(quantity) + Math.floor(units / 2)) / units);

    return quantity < 0 ? -magnitude : magnitude;
}

/** Puts a plus or minus in front of an amount already written without its sign. */
export function withSign(amount: number, text: string): string {
    return `${amount < 0 ? MINUS_SIGN : '+'}${text}`;
}

/** Stock below zero reads "minus 1,2 kg", since a sign alone is easy to miss. */
export function formatStock(sellBy: SellBy, stock: number): string {
    return stock < 0 ? `minus ${formatQuantity(sellBy, -stock)}` : formatQuantity(sellBy, stock);
}

/** How long stock lasts at last week's pace, in whole days, short enough for a table. */
export function formatDaysLeft(stock: number, daysLeft: number): string {
    if (stock === 0) {
        return 'Habis';
    }

    return daysLeft === 0 ? 'Kurang dari 1 hari' : `±${daysLeft} hari`;
}

/** A product Perlu dicek lists because it runs out before Pengaturan allow. */
export function describeRunningOut(
    product: Pick<ProductStock, 'name' | 'sell_by' | 'stock'> & { days_left: number },
): string {
    if (product.stock === 0) {
        return `Stok ${product.name} habis`;
    }

    const lasts = product.days_left === 0 ? 'kurang dari sehari' : `sekitar ${product.days_left} hari`;

    return `Stok ${product.name} tinggal ${formatQuantity(product.sell_by, product.stock)}, cukup ${lasts}`;
}

/**
 * How old the oldest stock is, and how much of it is left, short enough for a table. Each number
 * stays on one line with its unit when the cell wraps.
 */
export function formatStockAge(sellBy: SellBy, age: StockAge): string {
    return `${describeAge(age)}, ${keepTogether(formatQuantity(sellBy, age.quantity))}`;
}

function describeAge({ days, is_older }: StockAge): string {
    const kept = keepTogether(`${days} hari`);

    if (is_older) {
        return days === 0 ? 'Hari ini atau lebih lama' : `Lebih dari ${kept}`;
    }

    return days === 0 ? 'Hari ini' : kept;
}

function keepTogether(text: string): string {
    return text.replaceAll(' ', NO_BREAK_SPACE);
}

/** A product Perlu dicek lists because its stock is as old as the days it stays fresh. */
export function describeAging(
    product: Pick<AgingProduct, 'name' | 'sell_by' | 'stock_age' | 'shelf_life_days'>,
): string {
    const { stock_age: age } = product;
    const kept = describeAge(age).toLowerCase();

    return `${product.name} ${formatQuantity(product.sell_by, age.quantity)} sudah ${kept} di toko, tahan ${product.shelf_life_days} hari`;
}

export interface Profit {
    text: string;
    isLoss: boolean;
}

/** What a price per kg or paket leaves over its average cost, with the share of the cost a trader would quote. */
export function describeProfit(price: number, cost: number, unit: string): Profit | null {
    if (cost <= 0 || !(price > 0)) {
        return null;
    }

    const amount = price - cost;
    if (amount === 0) {
        return { text: 'Sama dengan modal', isLoss: false };
    }

    const percent = Math.round((Math.abs(amount) / cost) * 100);
    const label = amount > 0 ? 'Untung' : 'Rugi';

    return { text: `${label} ${formatRupiah(Math.abs(amount))}/${unit} (${percent}%)`, isLoss: amount < 0 };
}

/** Like "Jeruk 3 kg, Apel 1,5 kg": the fruit a packing took, as plus. */
export function describePackedFruit(fruits: PackedFruit[]): string {
    return fruits.map((fruit) => `${fruit.product_name} ${formatQuantity(fruit.sell_by, -fruit.quantity)}`).join(', ');
}

/** Products whose name holds `search`, whatever its case. The one with `search` as its code comes first, so Enter adds it. */
export function findProducts<T extends Pick<Product, 'name' | 'code'>>(products: T[], search: string): T[] {
    const keyword = search.trim().toLowerCase();
    const coded = products.find((product) => product.code !== null && String(product.code) === keyword);
    const named = products.filter((product) => product !== coded && product.name.toLowerCase().includes(keyword));

    return coded === undefined ? named : [coded, ...named];
}
