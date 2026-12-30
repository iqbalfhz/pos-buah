import { describe, expect, test } from 'vite-plus/test';

import {
    cashierCounts,
    describeLine,
    describeNote,
    drawerNotes,
    formatComparedDays,
    formatCount,
    formatHour,
    formatHourRange,
    formatMonth,
    formatShortDay,
    hoursPerDay,
    productQuantities,
    purchaseCounts,
    purchaseTotals,
    roundingOf,
    salesOf,
    supplierLabel,
} from '@/lib/reports';
import type { CashierSales, Earnings, StockLine, StockNote, SupplierPurchases } from '@/types';

describe('salesOf', () => {
    test('counts new bon as sales but not bon paid off', () => {
        const payments = {
            cash: 50_000,
            qris: 20_000,
            transfer: 0,
            bon: 39_000,
            bon_paid: 15_000,
            deposits: 0,
            deposits_used: 0,
            refunds: 0,
        };

        expect(salesOf(payments)).toBe(35_000 + 20_000 + 39_000);
    });

    test('counts an order when it is picked up, not when its deposit is paid', () => {
        // A 30.000 deposit today for one order, and another order picked up today paying 60.000 after its 40.000 deposit.
        const payments = {
            cash: 90_000,
            qris: 0,
            transfer: 0,
            bon: 0,
            bon_paid: 0,
            deposits: 30_000,
            deposits_used: 40_000,
            refunds: 0,
        };

        expect(salesOf(payments)).toBe(100_000);
    });

    test('takes off what returns paid back today, even for sales of earlier days', () => {
        // 25.000 sold in cash today, 5.000 of it paid back, and 40.000 of an earlier QRIS sale paid back.
        const payments = {
            cash: 20_000,
            qris: -40_000,
            transfer: 0,
            bon: 0,
            bon_paid: 0,
            deposits: 0,
            deposits_used: 0,
            refunds: 45_000,
        };

        expect(salesOf(payments)).toBe(-20_000);
    });
});

describe('describeLine', () => {
    const line = (fields: Partial<StockLine>): StockLine => ({
        kind: 'terjual',
        quantity: -1_000,
        balance: 9_000,
        first_at: '2026-12-22T03:00:00Z',
        last_at: '2026-12-22T03:00:00Z',
        transactions: null,
        supplier_name: null,
        note: null,
        user_name: null,
        stock_entry_id: null,
        ...fields,
    });

    test('names the supplier, the note, and who recorded it', () => {
        expect(describeLine(line({ kind: 'masuk', supplier_name: 'Bu Ani', user_name: 'Iqbal' }))).toBe(
            'dari Bu Ani · oleh Iqbal',
        );
        expect(describeLine(line({ kind: 'terbuang', note: 'busuk', user_name: 'Iqbal' }))).toBe('busuk · oleh Iqbal');
    });

    test('says fruit returned went to its supplier', () => {
        expect(describeLine(line({ kind: 'retur_pemasok', supplier_name: 'Bu Ani', note: 'Busuk' }))).toBe(
            'ke Bu Ani · Busuk',
        );
    });

    test('counts the transactions added up in a line', () => {
        expect(describeLine(line({ transactions: 38, user_name: 'Rina' }))).toBe('38 transaksi · oleh Rina');
        expect(describeLine(line({ kind: 'batal', transactions: 2 }))).toBe('2 transaksi');
    });

    test('is empty when there is nothing to tell', () => {
        expect(describeLine(line({ kind: 'packing' }))).toBe('');
    });
});

describe('describeNote', () => {
    const note = (fields: Partial<StockNote>): StockNote => ({
        id: 1,
        kind: 'masuk',
        quantity: 1_000,
        cost: 20_000,
        supplier_name: null,
        note: null,
        created_at: '2026-12-22T03:00:00Z',
        product_name: 'Jeruk',
        sell_by: 'berat',
        user_name: 'Iqbal',
        ...fields,
    });

    test('names the supplier, or else why', () => {
        expect(describeNote(note({ supplier_name: 'Bu Ani' }))).toBe('Bu Ani');
        expect(describeNote(note({ kind: 'terbuang', note: 'busuk' }))).toBe('busuk');
        expect(describeNote(note({ kind: 'packing' }))).toBeNull();
    });

    test('names both the supplier and why for fruit returned to them', () => {
        expect(describeNote(note({ kind: 'retur_pemasok', supplier_name: 'Bu Ani', note: 'Busuk' }))).toBe(
            'ke Bu Ani · Busuk',
        );
        // Stock recorded before suppliers had a list may have none.
        expect(describeNote(note({ kind: 'retur_pemasok', note: 'Busuk' }))).toBe('Busuk');
    });
});

describe('roundingOf', () => {
    const total = (sales: number, tax: number): Earnings => ({
        transactions: 2,
        sales,
        returns: 0,
        tax,
        cost: 0,
        discarded: 0,
        stock_difference: 0,
        store_costs: 0,
        forfeited_deposits: 0,
        shipping_fees: 0,
        profit: 0,
    });

    test('is what rounding totals to Rp500 added on top of the products', () => {
        expect(roundingOf(total(194_000, 0), [{ sales: 150_000 }, { sales: 43_875 }, { sales: 0 }])).toBe(125);
        expect(roundingOf(total(24_000, 0), [{ sales: 24_250 }])).toBe(-250);
    });

    test('leaves tax out, since products are counted without it', () => {
        expect(roundingOf(total(77_000, 7_000), [{ sales: 70_000 }])).toBe(0);
    });
});

describe('productQuantities', () => {
    test('says what a product sold and threw away, leaving out what did not happen', () => {
        expect(productQuantities({ sell_by: 'berat', sold: 1_250, markdown_sold: 0, discarded_quantity: 0 })).toBe(
            '1,25 kg terjual',
        );
        expect(productQuantities({ sell_by: 'berat', sold: 0, markdown_sold: 0, discarded_quantity: 2_000 })).toBe(
            'Tidak terjual, 2 kg terbuang',
        );
        expect(productQuantities({ sell_by: 'paket', sold: 3, markdown_sold: 2, discarded_quantity: 1 })).toBe(
            '3 paket terjual (2 paket obral), 1 paket terbuang',
        );
    });
});

describe('hoursPerDay', () => {
    test('averages each hour over the days that sold, keeping rupiah whole', () => {
        const hourly = {
            hours: [
                { hour: 8, transactions: 3, sales: 225_001 },
                { hour: 9, transactions: 0, sales: 0 },
            ],
            open_days: 2,
        };

        expect(hoursPerDay(hourly)).toEqual([
            { hour: 8, transactions: 1.5, sales: 112_501 },
            { hour: 9, transactions: 0, sales: 0 },
        ]);
    });

    test('leaves a single day as it is', () => {
        const hours = [{ hour: 10, transactions: 4, sales: 300_000 }];

        expect(hoursPerDay({ hours, open_days: 1 })).toEqual(hours);
    });
});

test('hours read the way the store writes times', () => {
    expect(formatHour(8)).toBe('08');
    expect(formatHour(21)).toBe('21');
    expect(formatHourRange(8)).toBe('08.00–08.59');
});

test('averages keep one decimal at most', () => {
    expect(formatCount(3)).toBe('3');
    expect(formatCount(1.5)).toBe('1,5');
    expect(formatCount(4 / 3)).toBe('1,3');
});

describe('store days', () => {
    test('names the month a day falls in', () => {
        expect(formatMonth('2026-12-01')).toBe('Desember 2026');
        expect(formatMonth('2026-12-31')).toBe('Desember 2026');
    });

    test('shortens a day for lists', () => {
        expect(formatShortDay('2026-12-27')).toBe('27 Des 2026');
    });

    test('names the days a report is held against', () => {
        expect(formatComparedDays('2026-12-27', '2026-12-27')).toBe('27 Des 2026');
        expect(formatComparedDays('2026-11-01', '2026-11-28')).toBe('1–28 Nov 2026');
        expect(formatComparedDays('2026-11-30', '2026-12-02')).toBe('30 Nov\u2009–\u20092 Des 2026');
    });
});

describe('cashiers', () => {
    const quiet: CashierSales = {
        user_id: 2,
        name: 'Rina',
        transactions: 3,
        sales: 58_500,
        voids: 0,
        voided: 0,
        returns: 0,
        refunded: 0,
        cash_short: 0,
        cash_over: 0,
        uncounted_shifts: 0,
    };

    test('count voids and returns under the name only when there are some', () => {
        expect(cashierCounts(quiet)).toBe('3 transaksi');
        expect(cashierCounts({ ...quiet, voids: 1, returns: 2 })).toBe('3 transaksi · 1 batal · 2 retur');
    });

    test('note drawers short, over, and never counted, short first', () => {
        expect(drawerNotes(quiet)).toEqual([]);
        expect(drawerNotes({ ...quiet, cash_short: 2_000, cash_over: 500, uncounted_shifts: 1 })).toEqual([
            { text: 'Kurang Rp2.000', isShort: true },
            { text: 'Lebih Rp500', isShort: false },
            { text: '1 shift belum dihitung', isShort: false },
        ]);
    });
});

describe('supplier purchases', () => {
    const budi: SupplierPurchases = {
        supplier_id: 3,
        supplier_name: 'Pak Budi',
        entries: 2,
        bought: 110_000,
        returned: 0,
        net: 110_000,
        unpaid: 70_000,
    };
    const nameless: SupplierPurchases = {
        ...budi,
        supplier_id: null,
        supplier_name: null,
        entries: 1,
        bought: 500_000,
        returned: 30_000,
        net: 470_000,
        unpaid: 0,
    };

    test('name entries without a supplier for what they are', () => {
        expect(supplierLabel(budi)).toBe('Pak Budi');
        expect(supplierLabel(nameless)).toBe('Tanpa pemasok');
    });

    test('count entries under the name, and returns only when there are some', () => {
        expect(purchaseCounts(budi)).toBe('2 stok masuk');
        expect(purchaseCounts(nameless)).toBe('1 stok masuk · retur Rp30.000');
    });

    test('add every supplier up', () => {
        expect(purchaseTotals([])).toEqual({ entries: 0, bought: 0, returned: 0, net: 0, unpaid: 0 });
        expect(purchaseTotals([budi, nameless])).toEqual({
            entries: 3,
            bought: 610_000,
            returned: 30_000,
            net: 580_000,
            unpaid: 70_000,
        });
    });
});
