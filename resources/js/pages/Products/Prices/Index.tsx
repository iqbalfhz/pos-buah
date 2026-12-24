import Badge from '@/components/Badge';
import DataTable from '@/components/DataTable';
import EmptyState from '@/components/EmptyState';
import PageHeader from '@/components/PageHeader';
import TextLink from '@/components/TextLink';
import AppLayout from '@/layouts/AppLayout';
import { describeWholesale, formatRupiah, PRICE_UNITS } from '@/lib/products';
import { formatStoreTime } from '@/lib/shifts';
import type { PriceChange, Product } from '@/types';

// On a phone, who changed it and the cost sit under the time so the table fits.
const WIDE_ONLY = 'hidden sm:table-cell';
const WRAPS_ON_PHONE = 'whitespace-normal sm:whitespace-nowrap';

interface Props {
    product: Product;
    /** Newest first. */
    changes: PriceChange[];
}

export default function ProductPricesIndex({ product, changes }: Props) {
    const unit = PRICE_UNITS[product.sell_by];
    const isWeighed = product.sell_by === 'berat';

    return (
        <AppLayout title="Riwayat harga">
            <PageHeader
                title={product.name}
                description="Riwayat harga, terbaru di atas. Modal adalah modal rata-rata saat harganya diubah."
                back={{ href: '/prices/edit', label: 'Harga' }}
                actions={<TextLink href={`/products/${product.id}/stock-movements`}>Kartu stok</TextLink>}
            />

            {changes.length === 0 ? (
                <EmptyState>Harganya belum pernah diubah sejak riwayat harga mulai dicatat.</EmptyState>
            ) : (
                <DataTable>
                    <thead>
                        <tr>
                            <th>Waktu</th>
                            <th>Eceran per {unit}</th>
                            {isWeighed && <th>Grosir</th>}
                            <th className={WIDE_ONLY}>Modal per {unit}</th>
                            <th className={WIDE_ONLY}>Oleh</th>
                        </tr>
                    </thead>
                    <tbody>
                        {changes.map((change) => (
                            <ChangeRow key={change.id} change={change} isWeighed={isWeighed} />
                        ))}
                    </tbody>
                </DataTable>
            )}
        </AppLayout>
    );
}

function ChangeRow({ change, isWeighed }: { change: PriceChange; isWeighed: boolean }) {
    const isFirst = change.previous_price === null;
    const cost = change.avg_cost > 0 ? formatRupiah(change.avg_cost) : 'Belum ada';

    return (
        <tr className="align-top">
            <td className={WRAPS_ON_PHONE}>
                <span className="flex flex-wrap items-center gap-2">
                    {formatStoreTime(change.created_at)}
                    {isFirst && <Badge>Harga awal</Badge>}
                </span>
                <span className="block text-xs text-ink/60 sm:hidden">
                    {change.by}, modal {cost}
                </span>
            </td>
            <td className={WRAPS_ON_PHONE}>
                <Price
                    before={change.previous_price === null ? null : formatRupiah(change.previous_price)}
                    after={formatRupiah(change.price)}
                />
            </td>
            {isWeighed && (
                <td className={WRAPS_ON_PHONE}>
                    <Price
                        before={
                            isFirst
                                ? null
                                : describeWholesale(change.previous_wholesale_price, change.previous_wholesale_min_gram)
                        }
                        after={describeWholesale(change.wholesale_price, change.wholesale_min_gram)}
                    />
                </td>
            )}
            <td className={WIDE_ONLY}>{cost}</td>
            <td className={WIDE_ONLY}>{change.by}</td>
        </tr>
    );
}

/** The price after the change, with the one before it when that one was different. */
function Price({ before, after }: { before: string | null; after: string }) {
    return (
        <>
            {after}
            {before !== null && before !== after && (
                <span className="block text-xs text-ink/60">Sebelumnya {before}</span>
            )}
        </>
    );
}
