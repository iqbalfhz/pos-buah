import { describe, expect, test } from 'vite-plus/test';

import { axisTicks, changeFrom, describeChange, greeting, initials, profitChangeFrom } from '@/lib/dashboard';

describe('changeFrom', () => {
    test('compares with yesterday in whole percents', () => {
        expect(changeFrom(200_000, 250_000)).toEqual({ direction: 'up', percent: 25 });
        expect(changeFrom(200_000, 150_000)).toEqual({ direction: 'down', percent: 25 });
        expect(changeFrom(200_000, 200_400)).toEqual({ direction: 'same', percent: 0 });
    });

    test('has nothing to compare with after a day without sales', () => {
        expect(changeFrom(0, 250_000)).toBeNull();
    });

    test('counts a loss turning into profit as going up', () => {
        expect(changeFrom(-10_000, 5_000)).toEqual({ direction: 'up', percent: 150 });
    });
});

describe('profitChangeFrom', () => {
    test('compares with a profit before in whole percents', () => {
        expect(profitChangeFrom(200_000, 250_000)).toEqual({ direction: 'up', percent: 25 });
        expect(profitChangeFrom(200_000, -50_000)).toEqual({ direction: 'down', percent: 125 });
    });

    test('counts in rupiah after a loss or nothing, where percents mislead', () => {
        expect(profitChangeFrom(-50_000, 100_000)).toEqual({ direction: 'up', amount: 150_000 });
        expect(profitChangeFrom(0, -20_000)).toEqual({ direction: 'down', amount: 20_000 });
        expect(profitChangeFrom(-20_000, -20_000)).toEqual({ direction: 'same', amount: 0 });
    });
});

describe('describeChange', () => {
    test('says how far a figure moved', () => {
        expect(describeChange({ direction: 'up', percent: 12 })).toBe('Naik 12% dari');
        expect(describeChange({ direction: 'down', amount: 20_000 })).toBe('Turun Rp20.000 dari');
        expect(describeChange({ direction: 'same', percent: 0 })).toBe('Sama dengan');
    });
});

describe('axisTicks', () => {
    test('rounds the steps and covers both ends', () => {
        expect(axisTicks(0, 174_500)).toEqual([0, 50_000, 100_000, 150_000, 200_000]);
        expect(axisTicks(-30_000, 90_000)).toEqual([-50_000, 0, 50_000, 100_000]);
    });

    test('keeps a flat week on one line', () => {
        expect(axisTicks(0, 0)).toEqual([0]);
    });
});

describe('greeting', () => {
    test('follows the store clock', () => {
        expect(greeting(Date.parse('2026-12-22T02:00:00Z'))).toBe('Selamat pagi');
        expect(greeting(Date.parse('2026-12-22T07:30:00Z'))).toBe('Selamat siang');
        expect(greeting(Date.parse('2026-12-22T09:00:00Z'))).toBe('Selamat sore');
        expect(greeting(Date.parse('2026-12-22T14:00:00Z'))).toBe('Selamat malam');
    });
});

test('initials take the first two words', () => {
    expect(initials('Pemilik Contoh Toko')).toBe('PC');
    expect(initials('Rina')).toBe('R');
});
