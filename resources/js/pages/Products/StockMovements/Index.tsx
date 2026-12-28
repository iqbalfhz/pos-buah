import { Link } from '@inertiajs/react';

import DataTable from '@/components/DataTable';
import PageHeader from '@/components/PageHeader';
import PeriodPicker from '@/components/PeriodPicker';
import TextLink from '@/components/TextLink';
import AppLayout from '@/layouts/AppLayout';
import { formatQuantity, formatStock, formatStockAge, withSign } from '@/lib/products';
import { describeLine, formatDays, MOVEMENT_LABELS } from '@/lib/reports';
import { formatStoreTimes } from '@/lib/shifts';
import type { Period, Product, SellBy, StockAge, StockCard, StockLine } from '@/types';

// On a phone, the time sits under the note so the table fits without scrolling.
const WIDE_ONLY = 'hidden sm:table-cell';

interface Props {
    product: Product;
    period: Period;
    date: string;
    days: { first: string; last: string };
    card: StockCard;
    /** How old the stock is today, whatever day the card shows. */
    stock_age: StockAge | null;
}

export default function ProductsStockMovementsIndex({ product, period, date, days, card, stock_age }: Props) {
    return (
        <AppLayout title={`Kartu stok ${product.name}`}>
            <PageHeader
                title={product.name}
                description={
                    <span className="flex flex-wrap items-center gap-x-3 gap-y-1">
                        Kartu stok, {formatDays(days.first, days.last)}
                        <TextLink href={`/products/${product.id}/prices`}>Riwayat harga</TextLink>
                        {stock_age && (
                            <span>
                                Umur stok sekarang: {formatStockAge(product.sell_by, stock_age)}
                                {product.shelf_life_days !== null && `, tahan ${product.shelf_life_days} hari`}
                            </span>
                        )}
                    </span>
                }
                back={{ href: '/products', label: 'Produk' }}
                actions={<PeriodPicker path={`/products/${product.id}/stock-movements`} period={period} date={date} />}
            />

            <DataTable>
                <thead>
                    <tr>
                        <th className={WIDE_ONLY}>Waktu</th>
                        <th>Catatan</th>
                        <th className="text-right">Perubahan</th>
                        <th className="text-right">Sisa</th>
                    </tr>
                </thead>
                <tbody>
                    <BalanceRow label="Stok awal" sellBy={product.sell_by} stock={card.opening} />
                    {card.lines.length === 0 ? (
                        <tr>
                            <td className={WIDE_ONLY} />
                            <td colSpan={3} className="text-ink/60">
                                Tidak ada perubahan stok.
                            </td>
                        </tr>
                    ) : (
                        card.lines.map((line, index) => (
                            // The lines never move, and two can share a kind and a time.
                            <LineRow key={index} line={line} sellBy={product.sell_by} />
                        ))
                    )}
                    <BalanceRow label="Stok akhir" sellBy={product.sell_by} stock={card.closing} />
                </tbody>
            </DataTable>
        </AppLayout>
    );
}

function BalanceRow({ label, sellBy, stock }: { label: string; sellBy: SellBy; stock: number }) {
    return (
        <tr className="bg-ink/[0.03] font-medium">
            <td className={WIDE_ONLY} />
            <td>{label}</td>
            <td />
            <td className={`text-right ${stock < 0 ? 'text-brick' : ''}`}>{formatStock(sellBy, stock)}</td>
        </tr>
    );
}

function LineRow({ line, sellBy }: { line: StockLine; sellBy: SellBy }) {
    const time = formatStoreTimes(line.first_at, line.last_at);
    const details = describeLine(line);

    return (
        <tr className="align-top">
            <td className={WIDE_ONLY}>{time}</td>
            <td className="whitespace-normal">
                {line.stock_entry_id === null ? (
                    <span className="font-medium">{MOVEMENT_LABELS[line.kind]}</span>
                ) : (
                    <Link
                        href={`/stock-entries/${line.stock_entry_id}`}
                        className="font-medium text-pine hover:underline"
                    >
                        {MOVEMENT_LABELS[line.kind]}
                    </Link>
                )}
                {details && <span className="block text-xs text-ink/60">{details}</span>}
                <span className="block text-xs text-ink/60 sm:hidden">{time}</span>
            </td>
            <td className="text-right">{withSign(line.quantity, formatQuantity(sellBy, Math.abs(line.quantity)))}</td>
            <td className={`text-right ${line.balance < 0 ? 'text-brick' : ''}`}>
                {formatStock(sellBy, line.balance)}
            </td>
        </tr>
    );
}
