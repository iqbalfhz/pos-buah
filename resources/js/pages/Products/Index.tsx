import { Form, Link } from '@inertiajs/react';
import { Plus, Search } from 'lucide-react';

import Badge from '@/components/Badge';
import ButtonLink from '@/components/ButtonLink';
import DataTable from '@/components/DataTable';
import EmptyState from '@/components/EmptyState';
import PageHeader from '@/components/PageHeader';
import AppLayout from '@/layouts/AppLayout';
import { formatKg, formatQuantity, formatRupiah, PRICE_UNITS, SELL_BY_LABELS } from '@/lib/products';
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

            <Form action="/products" method="get" className="mb-6 max-w-md">
                <label className="relative block">
                    <Search
                        size={18}
                        className="pointer-events-none absolute top-1/2 left-4 -translate-y-1/2 text-ink/40"
                        aria-hidden
                    />
                    <input
                        type="search"
                        name="search"
                        defaultValue={search}
                        placeholder="Cari nama, lalu tekan Enter"
                        aria-label="Cari produk"
                        className="w-full rounded-full bg-ink/[0.06] py-3 pr-4 pl-11 outline-none focus:bg-ink/[0.09] focus:ring-2 focus:ring-pine/40"
                    />
                </label>
            </Form>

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
    const isMinus = product.stock < 0;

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
            <td className={`text-right ${isMinus ? 'font-medium text-brick' : ''}`}>
                {isMinus
                    ? `minus ${formatQuantity(product.sell_by, -product.stock)}`
                    : formatQuantity(product.sell_by, product.stock)}
            </td>
            <td className="text-right">{product.avg_cost > 0 ? `${formatRupiah(product.avg_cost)} /${unit}` : '—'}</td>
            <td className="text-right">
                <Link href={`/products/${product.id}/edit`} className="font-medium text-pine hover:underline">
                    Ubah
                </Link>
            </td>
        </tr>
    );
}
