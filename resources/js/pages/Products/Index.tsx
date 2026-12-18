import { Form, Link } from '@inertiajs/react';

import AppLayout from '@/layouts/AppLayout';
import { formatKg, formatRupiah, PRICE_UNITS, SELL_BY_LABELS } from '@/lib/products';
import type { Product } from '@/types';

interface Props {
    products: Product[];
    search: string;
}

export default function ProductsIndex({ products, search }: Props) {
    return (
        <AppLayout title="Produk">
            <div className="flex flex-wrap items-end justify-between gap-4">
                <h1 className="font-serif text-4xl">Produk</h1>
                <Link
                    href="/products/create"
                    className="rounded-full bg-pine px-5 py-2.5 text-sm font-medium text-paper transition-colors hover:bg-pine/90"
                >
                    Tambah produk
                </Link>
            </div>

            <Form action="/products" method="get" className="mt-8">
                <input
                    type="search"
                    name="search"
                    defaultValue={search}
                    placeholder="Cari nama buah atau paket, lalu tekan Enter"
                    aria-label="Cari produk"
                    className="w-full rounded-md bg-ink/[0.06] px-4 py-3 outline-none focus:bg-ink/[0.09] focus:ring-2 focus:ring-pine/40"
                />
            </Form>

            {products.length === 0 ? (
                <p className="mt-10 text-ink/60">
                    {search ? `Tidak ada produk bernama "${search}".` : 'Belum ada produk.'}
                </p>
            ) : (
                <table className="mt-8 w-full text-left text-sm">
                    <thead className="border-b border-ink/15 text-ink/60">
                        <tr>
                            <th className="py-2 pr-4 font-medium">Nama</th>
                            <th className="py-2 pr-4 font-medium">Cara jual</th>
                            <th className="py-2 pr-4 text-right font-medium">Eceran</th>
                            <th className="py-2 pr-4 font-medium">Grosir</th>
                            <th className="py-2 pr-4 text-right font-medium">Stok</th>
                            <th className="py-2 pr-4 text-right font-medium">Modal</th>
                            <th className="py-2" />
                        </tr>
                    </thead>
                    <tbody>
                        {products.map((product) => (
                            <ProductRow key={product.id} product={product} />
                        ))}
                    </tbody>
                </table>
            )}
        </AppLayout>
    );
}

function ProductRow({ product }: { product: Product }) {
    const unit = PRICE_UNITS[product.sell_by];

    return (
        <tr className={`border-b border-ink/10 ${product.is_active ? '' : 'text-ink/45'}`}>
            <td className="py-3 pr-4">
                <span className="font-medium">{product.name}</span>
                {!product.is_active && (
                    <span className="ml-2 rounded-full bg-ink/[0.08] px-2 py-0.5 text-xs">Nonaktif</span>
                )}
            </td>
            <td className="py-3 pr-4">{SELL_BY_LABELS[product.sell_by]}</td>
            <td className="py-3 pr-4 text-right tabular-nums">
                {formatRupiah(product.price)} /{unit}
            </td>
            <td className="py-3 pr-4">
                {product.wholesale_price !== null && product.wholesale_min_gram !== null
                    ? `${formatRupiah(product.wholesale_price)} /kg, mulai ${formatKg(product.wholesale_min_gram)}`
                    : '—'}
            </td>
            <td className="py-3 pr-4 text-right tabular-nums">
                {product.sell_by === 'berat' ? formatKg(product.stock) : `${product.stock} paket`}
            </td>
            <td className="py-3 pr-4 text-right tabular-nums">
                {product.avg_cost > 0 ? `${formatRupiah(product.avg_cost)} /${unit}` : '—'}
            </td>
            <td className="py-3 text-right">
                <Link href={`/products/${product.id}/edit`} className="font-medium text-pine hover:underline">
                    Ubah
                </Link>
            </td>
        </tr>
    );
}
