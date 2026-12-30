import { Link } from '@inertiajs/react';
import { Plus } from 'lucide-react';

import Badge from '@/components/Badge';
import ButtonLink from '@/components/ButtonLink';
import DataTable from '@/components/DataTable';
import DaysLeft from '@/components/DaysLeft';
import EmptyState from '@/components/EmptyState';
import PageHeader from '@/components/PageHeader';
import SearchForm from '@/components/SearchForm';
import StockAgeText from '@/components/StockAgeText';
import AppLayout from '@/layouts/AppLayout';
import { formatKg, formatQuantity, formatRupiah, formatStock, PRICE_UNITS, SELL_BY_LABELS } from '@/lib/products';
import type { ProductStock } from '@/types';

const WIDE_ONLY = 'hidden sm:table-cell';
/** The price units already say how a product is sold, so this column waits for a very wide screen. */
const EXTRA_WIDE_ONLY = 'hidden 2xl:table-cell';

interface Props {
    products: ProductStock[];
    search: string;
}

export default function ProductsIndex({ products, search }: Props) {
    const addProduct = (
        <ButtonLink href="/products/create" icon={Plus}>
            Tambah produk
        </ButtonLink>
    );

    return (
        <AppLayout title="Produk" wide>
            <PageHeader
                title="Produk"
                description="Buah timbang dan paket yang dijual. Harganya diubah di halaman Harga."
                actions={addProduct}
            />

            <SearchForm action="/products" search={search} label="Cari produk" />

            {products.length === 0 ? (
                <EmptyState action={!search && addProduct}>
                    {search ? `Tidak ada produk bernama "${search}".` : 'Belum ada produk.'}
                </EmptyState>
            ) : (
                <DataTable>
                    <thead>
                        <tr>
                            <th>Nama</th>
                            <th className={EXTRA_WIDE_ONLY}>Cara jual</th>
                            <th className={`${WIDE_ONLY} text-right`}>Eceran</th>
                            <th className={WIDE_ONLY}>Grosir</th>
                            <th className="text-right">Stok</th>
                            <th className={`${WIDE_ONLY} text-right`}>Cukup untuk</th>
                            <th className={`${WIDE_ONLY} text-right`}>Umur stok</th>
                            <th className={`${WIDE_ONLY} text-right`}>Modal</th>
                            <th />
                        </tr>
                    </thead>
                    <tbody>
                        {products.map((product) => (
                            <ProductRow key={product.id} product={product} />
                        ))}
                    </tbody>
                </DataTable>
            )}
        </AppLayout>
    );
}

function ProductRow({ product }: { product: ProductStock }) {
    const unit = PRICE_UNITS[product.sell_by];

    return (
        <tr className={product.is_active ? '' : 'text-ink/45'}>
            <td className="whitespace-normal">
                <span className="flex items-center gap-2">
                    <span className="font-medium">{product.name}</span>
                    {!product.is_active && <Badge>Nonaktif</Badge>}
                </span>
                {product.code !== null && <span className="block text-sm text-ink/60">Kode {product.code}</span>}
            </td>
            <td className={EXTRA_WIDE_ONLY}>{SELL_BY_LABELS[product.sell_by]}</td>
            <td className={`${WIDE_ONLY} text-right`}>
                {formatRupiah(product.price)} /{unit}
            </td>
            <td className={WIDE_ONLY}>
                {product.wholesale_price !== null && product.wholesale_min_gram !== null ? (
                    <>
                        {formatRupiah(product.wholesale_price)} /kg
                        <span className="block text-ink/60">mulai {formatKg(product.wholesale_min_gram)}</span>
                    </>
                ) : (
                    '—'
                )}
            </td>
            <td className={`text-right ${product.stock < 0 ? 'font-medium text-brick' : ''}`}>
                {formatStock(product.sell_by, product.stock)}
                <span className="block text-xs font-normal sm:hidden">
                    <DaysLeft product={product} />
                </span>
                {product.is_aging && (
                    <span className="block text-xs font-normal whitespace-normal sm:hidden">
                        <StockAgeText product={product} />
                    </span>
                )}
            </td>
            <td className={`${WIDE_ONLY} text-right`}>
                {product.days_left === null ? (
                    '—'
                ) : (
                    <>
                        <DaysLeft product={product} />
                        <span className="block text-ink/60">
                            {formatQuantity(product.sell_by, product.used_last_week)} dalam 7 hari
                        </span>
                    </>
                )}
            </td>
            <td className={`${WIDE_ONLY} whitespace-normal text-right`}>
                {product.stock_age === null ? (
                    '—'
                ) : (
                    <>
                        <StockAgeText product={product} />
                        {product.shelf_life_days !== null && (
                            <span className="block text-ink/60">tahan {product.shelf_life_days} hari</span>
                        )}
                    </>
                )}
            </td>
            <td className={`${WIDE_ONLY} text-right`}>
                {product.avg_cost > 0 ? `${formatRupiah(product.avg_cost)} /${unit}` : '—'}
            </td>
            <td className="text-right">
                <span className="inline-flex flex-col items-end gap-1">
                    <Link
                        href={`/products/${product.id}/stock-movements`}
                        className="font-medium text-pine hover:underline"
                    >
                        Kartu stok
                    </Link>
                    <Link href={`/products/${product.id}/edit`} className="font-medium text-pine hover:underline">
                        Ubah
                    </Link>
                </span>
            </td>
        </tr>
    );
}
