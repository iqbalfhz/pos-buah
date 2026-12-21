// Locks a text with the cashier's PIN. Neither the PIN nor its hash is stored: only the right PIN opens the lock.
import type { PinLocked } from '@/types';

/** Slows down guessing, since a PIN has only a million possibilities. */
const PIN_ITERATIONS = 600_000;
const SALT_BYTES = 16;
const IV_BYTES = 12;

export async function lockWithPin(text: string, pin: string): Promise<PinLocked> {
    const salt = crypto.getRandomValues(new Uint8Array(SALT_BYTES));
    const iv = crypto.getRandomValues(new Uint8Array(IV_BYTES));
    const bytes = await crypto.subtle.encrypt(
        { name: 'AES-GCM', iv },
        await keyFrom(pin, salt),
        new TextEncoder().encode(text),
    );

    return { salt, iv, bytes };
}

/** `null` when the PIN is wrong. */
export async function unlockWithPin({ salt, iv, bytes }: PinLocked, pin: string): Promise<string | null> {
    try {
        const text = await crypto.subtle.decrypt({ name: 'AES-GCM', iv }, await keyFrom(pin, salt), bytes);

        return new TextDecoder().decode(text);
    } catch (error) {
        if (error instanceof DOMException && error.name === 'OperationError') {
            return null;
        }

        throw error;
    }
}

async function keyFrom(pin: string, salt: Uint8Array<ArrayBuffer>): Promise<CryptoKey> {
    const pinKey = await crypto.subtle.importKey('raw', new TextEncoder().encode(pin), 'PBKDF2', false, ['deriveKey']);

    return await crypto.subtle.deriveKey(
        { name: 'PBKDF2', hash: 'SHA-256', salt, iterations: PIN_ITERATIONS },
        pinKey,
        { name: 'AES-GCM', length: 256 },
        false,
        ['encrypt', 'decrypt'],
    );
}
