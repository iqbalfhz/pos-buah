// Lets the cashier screen open without internet: who may log in with a PIN here, and what the screen shows.
import { CASHIER, COUNTERS, OFFLINE_LOGINS, readAll, readOne, resultOf, useStored, write } from '@/lib/database';
import { lockWithPin } from '@/lib/pinLock';
import { storeDay } from '@/lib/receipts';
import type { CashierScreen, CurrentShift, LastReceipt, OfflineAccount, OfflineLogin, Sale, User } from '@/types';

export const LAST_RECEIPT = 'last_receipt';
const SCREEN = 'screen';
const SHIFT = 'shift';

/** The shift this PC last saw open. */
export type KnownShift = CurrentShift & { user_id: number };

const readLogins = () => readAll<OfflineLogin>(OFFLINE_LOGINS);
const readScreen = () => readOne<CashierScreen>(CASHIER, SCREEN);
const readShift = () => readOne<KnownShift>(CASHIER, SHIFT);

export function useOfflineLogins(): OfflineLogin[] | null {
    return useStored(readLogins);
}

export function useKnownScreen(): CashierScreen | null {
    return useStored(readScreen);
}

export function useKnownShift(): KnownShift | null {
    return useStored(readShift);
}

export async function saveOfflineLogin(user: User, pin: string, offlinePass: string): Promise<void> {
    const login: OfflineLogin = {
        user_id: user.id,
        name: user.name,
        pin_set_at: user.pin_set_at,
        locked_pass: await lockWithPin(offlinePass, pin),
    };

    await write([OFFLINE_LOGINS], (transaction) => {
        transaction.objectStore(OFFLINE_LOGINS).put(login);
    });
}

/** Drops the logins of deactivated accounts and replaced PINs. */
export async function forgetOldLogins(accounts: OfflineAccount[]): Promise<void> {
    const pins = new Map(accounts.map((account) => [account.id, account.pin_set_at]));
    const old = (await readLogins()).filter((login) => pins.get(login.user_id) !== login.pin_set_at);

    if (old.length > 0) {
        await write([OFFLINE_LOGINS], (transaction) => {
            old.forEach((login) => transaction.objectStore(OFFLINE_LOGINS).delete(login.user_id));
        });
    }
}

export async function saveCashierScreen(screen: CashierScreen): Promise<void> {
    await write([CASHIER], (transaction) => {
        transaction.objectStore(CASHIER).put(screen, SCREEN);
    });
}

/** Follows the logged-in user's shift, so a closed shift can't be continued offline. */
export async function followShift(user: User, shift: CurrentShift | null): Promise<void> {
    await write([CASHIER], async (transaction) => {
        const store = transaction.objectStore(CASHIER);

        if (shift) {
            store.put({ ...shift, user_id: user.id } satisfies KnownShift, SHIFT);
            return;
        }

        const known = await resultOf<KnownShift | undefined>(store.get(SHIFT));
        if (known?.user_id === user.id) {
            store.delete(SHIFT);
        }
    });
}

/** Remembers an online sale's place in the day's sequence, in case the next sale is offline. */
export async function rememberReceipt(sale: Sale): Promise<void> {
    const last: LastReceipt = {
        day: storeDay(new Date(sale.created_at)),
        sequence: Number(sale.number.split('-').at(-1)),
    };

    await write([COUNTERS], (transaction) => {
        transaction.objectStore(COUNTERS).put(last, LAST_RECEIPT);
    });
}
