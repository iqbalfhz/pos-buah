import { expect, test } from 'vite-plus/test';

import { debtReminderText, orderSlipText, orderText, receiptText, whatsappLink, whatsappNumber } from '@/lib/whatsapp';
import type { Order, ReceiptSale, SaleItem, Settings, UnpaidBon } from '@/types';

const sale: ReceiptSale = {
    number: '22-12-26-1030-0003',
    tax_percent: 11,
    tax: 8_250,
    total: 83_000,
    payment_method: 'cash',
    paid_amount: 100_000,
    change_amount: 17_000,
    created_at: '2026-12-22T03:30:00Z',
};

const items: SaleItem[] = [
    {
        id: 1,
        product_name: 'Apel Fuji',
        sell_by: 'berat',
        price: 40_000,
        quantity: 1_250,
        discount: 5_000,
        subtotal: 45_000,
    },
    { id: 2, product_name: 'Pisang', sell_by: 'paket', price: 15_000, quantity: 2, discount: 0, subtotal: 30_000 },
];

const settings: Settings = {
    business_name: 'Buah Bang Iqbal',
    address: 'Jl. Melati 3\nBekasi',
    phone: '0812 0000 1111',
    social_media: null,
    receipt_footer: 'Terima kasih',
    receipt_paper_width: '58',
    tax_percent: 11,
    max_discount_percent: 0,
    debt_reminder_days: 14,
    stock_reminder_days: 2,
};

test('indonesian numbers become the international form WhatsApp links use', () => {
    expect(whatsappNumber('0812-3456-7890')).toBe('6281234567890');
    expect(whatsappNumber('+62 812 3456 7890')).toBe('6281234567890');
    expect(whatsappNumber('62 812.3456.7890')).toBe('6281234567890');
    expect(whatsappNumber(' (0812) 3456 7890 ')).toBe('6281234567890');
});

test('other numbers are refused rather than guessed', () => {
    const refused = [
        '',
        '0812',
        '812 3456 7890',
        '+65 9123 4567',
        '+62 0812 3456 7890',
        '0812 3456 7890 1234',
        '0812 abc 7890',
    ];

    for (const typed of refused) {
        expect(whatsappNumber(typed), typed).toBeNull();
    }
});

test('the message says what the printed receipt says', () => {
    expect(receiptText({ sale, items, itemsTotal: 75_000, cashier: 'Rina', settings })).toBe(
        [
            '*Buah Bang Iqbal*',
            'Jl. Melati 3\nBekasi',
            'Telp/WA 0812 0000 1111',
            '',
            'Struk 22-12-26-1030-0003',
            '22 Des 2026, 10.30',
            'Kasir: Rina',
            '',
            'Apel Fuji',
            '1,25 kg × Rp40.000 = Rp50.000',
            'Diskon: −Rp5.000',
            'Pisang',
            '2 paket × Rp15.000 = Rp30.000',
            '',
            'Jumlah: Rp75.000',
            'Pajak 11%: Rp8.250',
            'Pembulatan: −Rp250',
            '*Total: Rp83.000*',
            'Tunai: Rp100.000',
            'Kembalian: Rp17.000',
            '',
            'Terima kasih',
        ].join('\n'),
    );
});

test('lines the store left empty are left out', () => {
    const plainSale = { ...sale, tax_percent: 0, tax: 0, total: 75_000, change_amount: 25_000 };
    const plainSettings = { ...settings, address: null, phone: null, receipt_footer: null };

    const text = receiptText({ sale: plainSale, items, itemsTotal: 75_000, cashier: 'Rina', settings: plainSettings });

    expect(text.startsWith('*Buah Bang Iqbal*\n\nStruk')).toBe(true);
    expect(text).not.toContain('Pajak');
    expect(text.endsWith('Kembalian: Rp25.000')).toBe(true);
});

test('a bon names who owes it instead of the change', () => {
    const bonSale = { ...sale, payment_method: 'bon' as const, paid_amount: 83_000, change_amount: 0 };
    const bon = { customer: 'Bu Siti', debt: 283_000 };

    const text = receiptText({ sale: bonSale, items, itemsTotal: 75_000, cashier: 'Rina', settings, bon });

    expect(text).toContain('*Total: Rp83.000*\nBon: Rp83.000\nPelanggan: Bu Siti\nSisa utang: Rp283.000\n\n');
    expect(text).not.toContain('Kembalian');
});

test('the link opens a chat with that number and the receipt already typed', () => {
    const link = new URL(whatsappLink('6281234567890', '*Total: Rp83.000*\nTerima kasih & sampai jumpa'));

    expect(`${link.origin}${link.pathname}`).toBe('https://wa.me/6281234567890');
    expect(link.searchParams.get('text')).toBe('*Total: Rp83.000*\nTerima kasih & sampai jumpa');
});

test('a debt reminder lists the bon not paid off yet, oldest first', () => {
    const unpaidBon: UnpaidBon[] = [
        { id: 3, number: '18-12-26-1030-0003', created_at: '2026-12-18T03:30:00Z', total: 45_000, remaining: 20_000 },
        { id: 9, number: '20-12-26-0915-0011', created_at: '2026-12-20T02:15:00Z', total: 60_000, remaining: 60_000 },
    ];
    const today = Date.parse('2026-12-22T09:00:00Z');

    expect(debtReminderText({ customer: 'Bu Siti (warung)', debt: 80_000, unpaidBon, settings, today })).toBe(
        [
            '*Buah Bang Iqbal*',
            'Jl. Melati 3\nBekasi',
            'Telp/WA 0812 0000 1111',
            '',
            'Halo Bu Siti (warung),',
            'berikut bon yang belum lunas per 22 Des 2026:',
            '',
            '18 Des 2026 · 18-12-26-1030-0003',
            'Rp45.000 (sisa Rp20.000)',
            '20 Des 2026 · 20-12-26-0915-0011',
            'Rp60.000',
            '',
            '*Sisa utang: Rp80.000*',
            '',
            'Terima kasih.',
        ].join('\n'),
    );
});

test('an order greets the supplier and lists the fruit with its kilograms', () => {
    const lines = [
        { id: 1, name: 'Jeruk Medan', kilograms: 3 },
        { id: 2, name: 'Mangga', kilograms: 2.5 },
    ];

    expect(orderText('Buah Bang Iqbal', 'Pak Budi', lines)).toBe(
        [
            'Halo Pak Budi,',
            'pesanan dari Buah Bang Iqbal:',
            '',
            '- Jeruk Medan 3 kg',
            '- Mangga 2,5 kg',
            '',
            'Terima kasih.',
        ].join('\n'),
    );
    expect(orderText('Buah Bang Iqbal', null, lines).startsWith('Halo,\npesanan dari Buah Bang Iqbal:')).toBe(true);
});

test('a pickup receipt takes the deposit off before what is paid now', () => {
    const pickup = { ...sale, deposit: 50_000, paid_amount: 50_000, change_amount: 17_000 };

    const text = receiptText({ sale: pickup, items, itemsTotal: 75_000, cashier: 'Rina', settings });

    expect(text).toContain('*Total: Rp83.000*\nDP pesanan: −Rp50.000\nTunai: Rp50.000\nKembalian: Rp17.000\n\n');
});

test('a deposit that paid it all leaves nothing to pay at pickup', () => {
    const pickup = { ...sale, deposit: 83_000, paid_amount: 0, change_amount: 0 };

    const text = receiptText({ sale: pickup, items, itemsTotal: 75_000, cashier: 'Rina', settings });

    expect(text).toContain('*Total: Rp83.000*\nDP pesanan: −Rp83.000\n\n');
    expect(text).not.toContain('Tunai');
    expect(text).not.toContain('Kembalian');
});

test('an order slip says when to pick it up and what is left to pay', () => {
    const order: Order = {
        id: 12,
        customer_name: 'Bu Sari',
        phone: '0812 3456 7890',
        pickup_on: '2026-12-24',
        note: 'Pita merah',
        tax_percent: 11,
        tax: 8_250,
        total: 83_000,
        deposit: 50_000,
        deposit_method: 'transfer',
        cancelled_at: null,
        deposit_outcome: null,
        refund_shift_id: null,
        created_at: '2026-12-22T03:30:00Z',
    };
    const orderItems = items.map((item) => ({ ...item, product_id: item.id }));

    expect(orderSlipText({ order, items: orderItems, cashier: 'Rina', settings })).toBe(
        [
            '*Buah Bang Iqbal*',
            'Jl. Melati 3\nBekasi',
            'Telp/WA 0812 0000 1111',
            '',
            'Bukti pesanan #12',
            '22 Des 2026, 10.30',
            'Kasir: Rina',
            '',
            'Pemesan: Bu Sari',
            'Diambil: Kamis, 24 Desember 2026',
            'Catatan: Pita merah',
            '',
            'Apel Fuji',
            '1,25 kg × Rp40.000 = Rp50.000',
            'Diskon: −Rp5.000',
            'Pisang',
            '2 paket × Rp15.000 = Rp30.000',
            '',
            'Jumlah: Rp75.000',
            'Pajak 11%: Rp8.250',
            'Pembulatan: −Rp250',
            '*Total: Rp83.000*',
            'DP (Transfer): Rp50.000',
            '*Sisa saat diambil: Rp33.000*',
            '',
            'Terima kasih',
        ].join('\n'),
    );
});
