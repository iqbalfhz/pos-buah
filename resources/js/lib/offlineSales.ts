// Sales made without a connection, kept in this browser until the server has them.
import { COUNTERS, OFFLINE_SALES, readAll, resultOf, useStored, write } from '@/lib/database';
import { LAST_RECEIPT } from '@/lib/offlineCashier';
import { nextSequence, offlineReceiptNumber, storeDay } from '@/lib/receipts';
import type { LastReceipt, OfflineSale } from '@/types';

export function useOfflineSales(): OfflineSale[] {
    return useStored(allOfflineSales) ?? [];
}

/** Gives the sale its receipt number and writes it to disk, both or neither. */
export async function saveOfflineSale(
    draft: Omit<OfflineSale, 'number' | 'sequence' | 'rejection'>,
    serverReceipt: LastReceipt,
): Promise<OfflineSale> {
    return await write([OFFLINE_SALES, COUNTERS], async (transaction) => {
        const counters = transaction.objectStore(COUNTERS);
        const browserReceipt = await resultOf<LastReceipt | undefined>(counters.get(LAST_RECEIPT));

        const soldAt = new Date(draft.created_at);
        const day = storeDay(soldAt);
        const sequence = nextSequence(day, browserReceipt ? [serverReceipt, browserReceipt] : [serverReceipt]);
        const sale = { ...draft, sequence, number: offlineReceiptNumber(soldAt, sequence), rejection: null };

        transaction.objectStore(OFFLINE_SALES).add(sale);
        counters.put({ day, sequence } satisfies LastReceipt, LAST_RECEIPT);

        return sale;
    });
}

export async function allOfflineSales(): Promise<OfflineSale[]> {
    const kept = await readAll<OfflineSale>(OFFLINE_SALES);

    return kept.sort((first, second) => first.created_at.localeCompare(second.created_at));
}
