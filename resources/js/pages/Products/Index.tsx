import { Link } from '@inertiajs/react';
import { Plus } from 'lucide-react';

import Badge from '@/components/Badge';
import ButtonLink from '@/components/ButtonLink';
import DataTable from '@/components/DataTable';
import EmptyState from '@/components/EmptyState';
import PageHeader from '@/components/PageHeader';
import SearchForm from '@/components/SearchForm';
import AppLayout from '@/layouts/AppLayout';
import { formatKg, formatRupiah, formatStock, PRICE_UNITS, SELL_BY_LABELS } from '@/lib/products';
import type { Product } from '@/types';

interface Props {
    products: Product[];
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
                            <th>Cara jual</th>
                            <th className="text-right">Eceran</th>
                            <th>Grosir</th>
                            <th className="text-right">Stok</th>
                            <th className="text-right">Modal</th>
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

function ProductRow({ product }: { product: Product }) {
    const unit = PRICE_UNITS[product.sell_by];

    return (
        <tr className={product.is_active ? '' : 'text-ink/45'}>
            <td>
                <span className="flex items-center gap-2">
                    <span className="font-medium">{product.name}</span>
                    {!product.is_active && <Badge>Nonaktif</Badge>}
                </span>
            </td>
            <td>{SELL_BY_LABELS[product.sell_by]}</td>
            <td className="text-right">
                {formatRupiah(product.price)} /{unit}
            </td>
            <td>
                {product.wholesale_price !== null && product.wholesale_min_gram !== null
                    ? `${formatRupiah(product.wholesale_price)} /kg, mulai ${formatKg(product.wholesale_min_gram)}`
                    : '—'}
            </td>
            <td className={`text-right ${product.stock < 0 ? 'font-medium text-brick' : ''}`}>
                {formatStock(product.sell_by, product.stock)}
            </td>
            <td className="text-right">{product.avg_cost > 0 ? `${formatRupiah(product.avg_cost)} /${unit}` : '—'}</td>
            <td className="text-right">
                <span className="inline-flex gap-4">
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
