// What this browser keeps for selling without internet.
import { useEffect, useState } from 'react';

const DATABASE = 'pos-buah';
const DATABASE_VERSION = 3;

export const OFFLINE_SHIFTS = 'offline_shifts';
export const OFFLINE_SALES = 'offline_sales';
export const OFFLINE_LOGINS = 'offline_logins';
export const CASHIER = 'cashier';
export const COUNTERS = 'counters';

const STORES: Record<string, IDBObjectStoreParameters> = {
    [OFFLINE_SHIFTS]: { keyPath: 'uuid' },
    [OFFLINE_SALES]: { keyPath: 'uuid' },
    [OFFLINE_LOGINS]: { keyPath: 'user_id' },
    [CASHIER]: {},
    [COUNTERS]: {},
};
/** Made again by the next online visit, so a new version just drops the old shape of these. */
const COPIES = [OFFLINE_LOGINS, CASHIER];

const changes = new EventTarget();
let database: Promise<IDBDatabase> | undefined;

/** Reads again after every change. `read` must be the same function on each render. `null` while loading. */
export function useStored<Value>(read: () => Promise<Value>): Value | null {
    const [value, setValue] = useState<Value | null>(null);

    useEffect(() => {
        const load = () => void read().then(setValue);

        load();
        changes.addEventListener('change', load);

        return () => changes.removeEventListener('change', load);
    }, [read]);

    return value;
}

/** Runs `change` in one transaction, all or nothing. */
export async function write<Result>(
    stores: string[],
    change: (transaction: IDBTransaction) => Result | Promise<Result>,
): Promise<Result> {
    // "strict" waits for the disk, so a power cut right after a receipt doesn't lose the sale.
    const transaction = (await openDatabase()).transaction(stores, 'readwrite', { durability: 'strict' });
    const [result] = await Promise.all([change(transaction), commitOf(transaction)]);

    changes.dispatchEvent(new Event('change'));

    return result;
}

export async function readAll<Value>(store: string): Promise<Value[]> {
    return await resultOf<Value[]>((await openDatabase()).transaction(store).objectStore(store).getAll());
}

export async function readOne<Value>(store: string, key: string): Promise<Value | null> {
    const value = await resultOf<Value | undefined>(
        (await openDatabase()).transaction(store).objectStore(store).get(key),
    );

    return value ?? null;
}

export function resultOf<Result>(request: IDBRequest<Result>): Promise<Result> {
    return new Promise((resolve, reject) => {
        request.onsuccess = () => resolve(request.result);
        request.onerror = () => reject(request.error ?? new Error('IndexedDB request failed'));
    });
}

function openDatabase(): Promise<IDBDatabase> {
    if (!database) {
        const request = indexedDB.open(DATABASE, DATABASE_VERSION);

        request.onupgradeneeded = () => {
            for (const name of COPIES) {
                if (request.result.objectStoreNames.contains(name)) {
                    request.result.deleteObjectStore(name);
                }
            }
            for (const [name, options] of Object.entries(STORES)) {
                if (!request.result.objectStoreNames.contains(name)) {
                    request.result.createObjectStore(name, options);
                }
            }
        };
        database = resultOf(request);
    }

    return database;
}

function commitOf(transaction: IDBTransaction): Promise<void> {
    return new Promise((resolve, reject) => {
        transaction.oncomplete = () => resolve();
        transaction.onabort = () => reject(transaction.error ?? new Error('IndexedDB transaction aborted'));
    });
}
