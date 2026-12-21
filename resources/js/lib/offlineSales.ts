// Sales made without a connection, kept in this browser until the server has them.
import { COUNTERS, OFFLINE_SALES, readAll, resultOf, useStored, write } from '@/lib/database';
import { LAST_RECEIPT } from '@/lib/offlineCashier';
import { nextSequence, offlineReceiptNumber, storeDay } from '@/lib/receipts';
import type { LastReceipt, OfflineSale } from '@/types';

const SEND_LOCK = 'send-offline-sales';
const SEND_TIMEOUT_MS = 10_000;

const NO_CONTENT = 204;
const UNPROCESSABLE = 422;
const SERVER_ERROR = 500;

type Problem = 'unreachable' | 'signed_out';

export interface SendResult {
    sent: number;
    problem: Problem | null;
}

export function useOfflineSales(): OfflineSale[] {
    return useStored(allSales) ?? [];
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

/** Sends the kept sales in order. Returns `null` when another tab is already sending them. */
export async function sendOfflineSales(): Promise<SendResult | null> {
    return await navigator.locks.request(SEND_LOCK, { ifAvailable: true }, async (lock) => (lock ? sendAll() : null));
}

async function sendAll(): Promise<SendResult> {
    let sent = 0;

    for (const sale of await allSales()) {
        const outcome = await send(sale);

        if (outcome === 'unreachable' || outcome === 'signed_out') {
            return { sent, problem: outcome };
        }
        if (outcome === 'saved') {
            await changeSales((sales) => sales.delete(sale.uuid));
            sent++;
        } else {
            await changeSales((sales) => sales.put({ ...sale, rejection: outcome.rejection }));
        }
    }

    return { sent, problem: null };
}

async function send(sale: OfflineSale): Promise<'saved' | Problem | { rejection: string }> {
    let response: Response;

    try {
        response = await fetch('/offline-sales', {
            method: 'POST',
            headers: {
                Accept: 'application/json',
                'Content-Type': 'application/json',
                'X-XSRF-TOKEN': xsrfToken(),
            },
            body: JSON.stringify(sale),
            signal: AbortSignal.timeout(SEND_TIMEOUT_MS),
        });
    } catch {
        return 'unreachable';
    }

    if (response.status === NO_CONTENT) {
        return 'saved';
    }
    if (response.status === UNPROCESSABLE) {
        const { message } = (await response.json()) as { message: string };

        return { rejection: message };
    }

    // Anything else but a server error means the login ended, even a 200, which is the login page.
    return response.status >= SERVER_ERROR ? 'unreachable' : 'signed_out';
}

function xsrfToken(): string {
    const cookie = document.cookie.match(/(?:^|; )XSRF-TOKEN=([^;]*)/);

    return cookie ? decodeURIComponent(cookie[1]) : '';
}

async function allSales(): Promise<OfflineSale[]> {
    const kept = await readAll<OfflineSale>(OFFLINE_SALES);

    return kept.sort((first, second) => first.created_at.localeCompare(second.created_at));
}

async function changeSales(change: (sales: IDBObjectStore) => void): Promise<void> {
    await write([OFFLINE_SALES], (transaction) => change(transaction.objectStore(OFFLINE_SALES)));
}
