// Sales made without a connection, kept in this browser until the server has them.
import { useEffect, useState } from 'react';

import { nextSequence, offlineReceiptNumber, storeDay } from '@/lib/receipts';
import type { LastReceipt, OfflineSale } from '@/types';

const DATABASE = 'pos-buah';
const DATABASE_VERSION = 1;
const SALES = 'offline_sales';
const COUNTERS = 'counters';
const LAST_RECEIPT = 'last_receipt';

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

const changes = new EventTarget();

export function useOfflineSales(): OfflineSale[] {
    const [sales, setSales] = useState<OfflineSale[]>([]);

    useEffect(() => {
        const load = () => void allSales().then(setSales);

        load();
        changes.addEventListener('change', load);

        return () => changes.removeEventListener('change', load);
    }, []);

    return sales;
}

/** Gives the sale its receipt number and writes it to disk, both or neither. */
export async function saveOfflineSale(
    draft: Omit<OfflineSale, 'number' | 'sequence' | 'rejection'>,
    serverReceipt: LastReceipt,
): Promise<OfflineSale> {
    // "strict" waits for the disk, so a power cut right after the receipt doesn't lose the sale.
    const transaction = (await openDatabase()).transaction([SALES, COUNTERS], 'readwrite', { durability: 'strict' });
    const counters = transaction.objectStore(COUNTERS);
    const browserReceipt = await resultOf<LastReceipt | undefined>(counters.get(LAST_RECEIPT));

    const soldAt = new Date(draft.created_at);
    const day = storeDay(soldAt);
    const sequence = nextSequence(day, browserReceipt ? [serverReceipt, browserReceipt] : [serverReceipt]);
    const sale = { ...draft, sequence, number: offlineReceiptNumber(soldAt, sequence), rejection: null };

    transaction.objectStore(SALES).add(sale);
    counters.put({ day, sequence } satisfies LastReceipt, LAST_RECEIPT);
    await finished(transaction);

    return sale;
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
    const sales = (await openDatabase()).transaction(SALES).objectStore(SALES);
    const kept = await resultOf<OfflineSale[]>(sales.getAll());

    return kept.sort((first, second) => first.created_at.localeCompare(second.created_at));
}

async function changeSales(change: (sales: IDBObjectStore) => void): Promise<void> {
    const transaction = (await openDatabase()).transaction(SALES, 'readwrite');

    change(transaction.objectStore(SALES));
    await finished(transaction);
}

let database: Promise<IDBDatabase> | undefined;

function openDatabase(): Promise<IDBDatabase> {
    if (!database) {
        const request = indexedDB.open(DATABASE, DATABASE_VERSION);

        request.onupgradeneeded = () => {
            request.result.createObjectStore(SALES, { keyPath: 'uuid' });
            request.result.createObjectStore(COUNTERS);
        };
        database = resultOf(request);
    }

    return database;
}

function resultOf<Result>(request: IDBRequest<Result>): Promise<Result> {
    return new Promise((resolve, reject) => {
        request.onsuccess = () => resolve(request.result);
        request.onerror = () => reject(request.error ?? new Error('IndexedDB request failed'));
    });
}

function finished(transaction: IDBTransaction): Promise<void> {
    return new Promise((resolve, reject) => {
        transaction.oncomplete = () => {
            changes.dispatchEvent(new Event('change'));
            resolve();
        };
        transaction.onabort = () => reject(transaction.error ?? new Error('IndexedDB transaction aborted'));
    });
}
