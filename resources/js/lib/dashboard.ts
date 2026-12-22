import { STORE_TIME_ZONE } from '@/lib/shifts';

const MORNING_ENDS = 11;
const MIDDAY_ENDS = 15;
const AFTERNOON_ENDS = 18;
const PERCENT = 100;
const NICE_STEPS = [1, 2, 2.5, 5, 10];

const storeHourFormat = new Intl.DateTimeFormat('en-GB', {
    hour: 'numeric',
    hourCycle: 'h23',
    timeZone: STORE_TIME_ZONE,
});
const compactFormat = new Intl.NumberFormat('id-ID', { notation: 'compact', maximumFractionDigits: 1 });

export type Change = { direction: 'up' | 'down' | 'same'; percent: number } | null;

export function greeting(time: number): string {
    const hour = Number(storeHourFormat.format(time));

    if (hour < MORNING_ENDS) {
        return 'Selamat pagi';
    }
    if (hour < MIDDAY_ENDS) {
        return 'Selamat siang';
    }

    return hour < AFTERNOON_ENDS ? 'Selamat sore' : 'Selamat malam';
}

/** How far `today` moved from `yesterday`, or `null` when there is nothing to compare with. */
export function changeFrom(yesterday: number, today: number): Change {
    if (yesterday === 0) {
        return null;
    }

    const percent = Math.round((Math.abs(today - yesterday) / Math.abs(yesterday)) * PERCENT);
    if (percent === 0) {
        return { direction: 'same', percent };
    }

    return { direction: today > yesterday ? 'up' : 'down', percent };
}

/** Round axis values from `min` to `max`, both included, about `count` steps apart. */
export function axisTicks(min: number, max: number, count = 4): number[] {
    if (min === max) {
        return [min];
    }

    const roughStep = (max - min) / count;
    // Rupiah have no fractions, so a step is at least Rp1.
    const magnitude = Math.max(1, 10 ** Math.floor(Math.log10(roughStep)));
    const step = magnitude * (NICE_STEPS.find((nice) => nice * magnitude >= roughStep) ?? 10);
    const ticks = [];

    for (let tick = Math.floor(min / step) * step; tick < max + step; tick += step) {
        ticks.push(tick);
    }

    return ticks;
}

/** Like "Rp1,2 jt", for axis labels. */
export function formatCompactRupiah(amount: number): string {
    const sign = amount < 0 ? '−' : '';

    return `${sign}Rp${compactFormat.format(Math.abs(amount))}`;
}

/** Like "IQ" for Iqbal Fahrozi. */
export function initials(name: string): string {
    return name
        .split(/\s+/)
        .filter(Boolean)
        .slice(0, 2)
        .map((word) => word[0].toUpperCase())
        .join('');
}
