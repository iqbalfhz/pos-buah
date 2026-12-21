// Lets the cashier screen open without internet: who may log in with a PIN here, and what the screen shows.
import {
    CASHIER,
    COUNTERS,
    OFFLINE_LOGINS,
    OFFLINE_SHIFTS,
    readAll,
    readOne,
    resultOf,
    useStored,
    write,
} from '@/lib/database';
import { lockWithPin } from '@/lib/pinLock';
import { storeDay } from '@/lib/receipts';
import type {
    CashierScreen,
    CurrentShift,
    KnownShift,
    LastReceipt,
    OfflineAccount,
    OfflineLogin,
    OfflineShift,
    Sale,
    User,
} from '@/types';

export const LAST_RECEIPT = 'last_receipt';
export const KNOWN_SHIFT = 'shift';
const SCREEN = 'cashier_screen';
const ONLINE_USER = 'online_user';

const readLogins = () => readAll<OfflineLogin>(OFFLINE_LOGINS);
const readScreen = () => readOne<CashierScreen>(CASHIER, SCREEN);
const readShift = () => readOne<KnownShift>(CASHIER, KNOWN_SHIFT);
const readOnlineUser = () => readOne<number>(CASHIER, ONLINE_USER);

export function useOfflineLogins(): OfflineLogin[] | null {
    return useStored(readLogins);
}

export function useKnownScreen(): CashierScreen | null {
    return useStored(readScreen);
}

export function useKnownShift(): KnownShift | null {
    return useStored(readShift);
}

/** Whose session the server last saw on this PC. */
export function useOnlineUser(): number | null {
    return useStored(readOnlineUser);
}

export async function saveOfflineLogin(user: User, pin: string, offlinePass: string): Promise<void> {
    const login: OfflineLogin = {
        user_id: user.id,
        name: user.name,
        role: user.role,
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

/** Follows the logged-in user and their shift, so a closed shift can't be continued offline. */
export async function followOnline(user: User, shift: CurrentShift | null): Promise<void> {
    await write([CASHIER, OFFLINE_SHIFTS], async (transaction) => {
        const cashier = transaction.objectStore(CASHIER);
        cashier.put(user.id, ONLINE_USER);

        // Until an offline shift is sent, this PC knows better than the server.
        const shifts = await resultOf<OfflineShift[]>(transaction.objectStore(OFFLINE_SHIFTS).getAll());
        if (shifts.some((waiting) => waiting.rejection === null)) {
            return;
        }
        if (shift) {
            cashier.put({ ...shift, user_id: user.id } satisfies KnownShift, KNOWN_SHIFT);
            return;
        }

        const known = await resultOf<KnownShift | undefined>(cashier.get(KNOWN_SHIFT));
        if (known?.user_id === user.id) {
            cashier.delete(KNOWN_SHIFT);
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
