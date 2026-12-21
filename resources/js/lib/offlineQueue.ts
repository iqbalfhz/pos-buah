// Sends the work done without a connection, once the server can be reached.
import { OFFLINE_SALES, OFFLINE_SHIFTS, resultOf, write } from '@/lib/database';
import { allOfflineSales } from '@/lib/offlineSales';
import { allOfflineShifts } from '@/lib/offlineShifts';

const SEND_LOCK = 'send-offline-sales';
const SEND_TIMEOUT_MS = 10_000;

const NO_CONTENT = 204;
const UNPROCESSABLE = 422;
const SERVER_ERROR = 500;

type Problem = 'unreachable' | 'signed_out';

/** What a sale and a shift have in common while they wait. */
interface Kept {
    uuid: string;
    rejection: string | null;
}

export interface SendResult {
    sent: number;
    problem: Problem | null;
}

/** Returns `null` when another tab is already sending. */
export async function sendOfflineWork(): Promise<SendResult | null> {
    return await navigator.locks.request(SEND_LOCK, { ifAvailable: true }, async (lock) => (lock ? sendAll() : null));
}

/** Shifts go first, because the server saves a sale only in a shift it knows. */
async function sendAll(): Promise<SendResult> {
    const shifts = await sendInOrder('/offline-shifts', OFFLINE_SHIFTS, await allOfflineShifts());
    if (shifts.problem !== null) {
        return shifts;
    }

    const sales = await sendInOrder('/offline-sales', OFFLINE_SALES, await allOfflineSales());

    return { sent: shifts.sent + sales.sent, problem: sales.problem };
}

async function sendInOrder(url: string, store: string, records: Kept[]): Promise<SendResult> {
    let sent = 0;

    for (const record of records) {
        const outcome = await send(url, record);

        if (outcome === 'unreachable' || outcome === 'signed_out') {
            return { sent, problem: outcome };
        }
        if (outcome === 'saved') {
            await settle(store, record, (kept) => kept.delete(record.uuid));
            sent++;
        } else {
            await settle(store, record, (kept) => kept.put({ ...record, rejection: outcome.rejection }));
        }
    }

    return { sent, problem: null };
}

/** Leaves a record alone when it changed on its way, like a shift that was closed in the meantime. */
async function settle(store: string, sent: Kept, change: (kept: IDBObjectStore) => void): Promise<void> {
    await write([store], async (transaction) => {
        const kept = transaction.objectStore(store);
        const current = await resultOf<Kept | undefined>(kept.get(sent.uuid));

        if (JSON.stringify(current) === JSON.stringify(sent)) {
            change(kept);
        }
    });
}

async function send(url: string, record: Kept): Promise<'saved' | Problem | { rejection: string }> {
    let response: Response;

    try {
        response = await fetch(url, {
            method: 'POST',
            headers: {
                Accept: 'application/json',
                'Content-Type': 'application/json',
                'X-XSRF-TOKEN': xsrfToken(),
            },
            body: JSON.stringify(record),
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
