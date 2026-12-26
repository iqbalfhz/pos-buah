import { formatKg, GRAMS_PER_KG } from '@/lib/products';
import type { ShoppingGroup, ShoppingItem } from '@/types';

/** The days a shopping list may last, as the server allows. */
export const SHOPPING_DAYS = [1, 2, 3, 4, 5, 6, 7];

/** Kilograms typed for each fruit, by product id, as the fields hold them. */
export type Amounts = Record<number, string>;

export interface OrderLine {
    id: number;
    name: string;
    kilograms: number;
}

/** Each fruit starts at what the server suggests. */
export function suggestedAmounts(groups: ShoppingGroup[]): Amounts {
    return Object.fromEntries(groups.flatMap((group) => group.items.map((item) => [item.id, String(item.kilograms)])));
}

/** The fruit to order. Blank, zero, or anything but a number means not buying it. */
export function orderLines(items: ShoppingItem[], amounts: Amounts): OrderLine[] {
    return items.flatMap((item) => {
        const kilograms = Number(amounts[item.id]);

        return kilograms > 0 ? [{ id: item.id, name: item.name, kilograms }] : [];
    });
}

/** Like "2,5 kg". */
export function formatKilograms(kilograms: number): string {
    return formatKg(kilograms * GRAMS_PER_KG);
}
