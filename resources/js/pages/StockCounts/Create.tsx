import { Form, usePage } from '@inertiajs/react';
import { Plus } from 'lucide-react';
import { useState } from 'react';

import ButtonLink from '@/components/ButtonLink';
import DataTable from '@/components/DataTable';
import EmptyState from '@/components/EmptyState';
import Notice from '@/components/Notice';
import PageHeader from '@/components/PageHeader';
import SubmitButton from '@/components/SubmitButton';
import TableNumberInput from '@/components/TableNumberInput';
import AppLayout from '@/layouts/AppLayout';
import { formatQuantity, formatRupiah, stockValue } from '@/lib/products';
import type { Product } from '@/types';

const SCALE_UNITS: Record<Product['sell_by'], string> = {
    berat: 'g',
    paket: 'paket',
};

// On a phone, stock and difference sit inside the other cells so the table fits without scrolling.
const WIDE_ONLY = 'hidden text-right sm:table-cell';

interface Props {
    products: Product[];
}

export default function StockCountsCreate({ products }: Props) {
    // What the scale said, by product id. Blank means not weighed.
    const [counted, setCounted] = useState<Record<number, string>>({});
    const recount = recountedIds(usePage().flash.recount);
    const weighed = products.filter((product) => (counted[product.id] ?? '') !== '');
    const totalDifference = weighed.reduce(
        (sum, product) => sum + stockValue(product, Number(counted[product.id]) - product.stock),
        0,
    );

    return (
        <AppLayout title="Stok opname" wide>
            <PageHeader
                title="Stok opname"
                description="Timbang buah yang ada di toko, lalu tulis hasilnya. Kosongkan produk yang tidak ditimbang. Kurang atau lebihnya masuk ke laba, dihitung dengan modal rata-rata. Kirim dulu penjualan offline yang tertunda, supaya stok tercatat sudah lengkap."
            />

            {products.length === 0 ? (
                <EmptyState
                    action={
                        <ButtonLink href="/products/create" icon={Plus}>
                            Tambah produk
                        </ButtonLink>
                    }
                >
                    Belum ada produk aktif.
                </EmptyState>
            ) : (
                <Form action="/stock-counts" method="post" onSuccess={() => setCounted({})}>
                    {({ errors, processing }) => (
                        <>
                            {Object.keys(errors).length > 0 && (
                                <Notice tone="danger" className="mb-6">
                                    {errors.counts ??
                                        'Belum ada yang disimpan. Perbaiki kolom yang ditandai merah, lalu simpan lagi.'}
                                </Notice>
                            )}

                            <DataTable>
                                <thead>
                                    <tr>
                                        <th>Produk</th>
                                        <th className={WIDE_ONLY}>Stok tercatat</th>
                                        <th>Hasil timbang</th>
                                        <th className={WIDE_ONLY}>Selisih</th>
                                    </tr>
                                </thead>
                                <tbody>
                                    {products.map((product, index) => (
                                        <CountRow
                                            key={product.id}
                                            product={product}
                                            index={index}
                                            value={counted[product.id] ?? ''}
                                            onChange={(value) => setCounted({ ...counted, [product.id]: value })}
                                            error={errors[`counts.${index}.counted`]}
                                            needsRecount={recount.includes(product.id)}
                                        />
                                    ))}
                                </tbody>
                            </DataTable>

                            {/* Stays in reach while scrolling a long list of products. */}
                            <div className="sticky bottom-0 mt-6 flex flex-wrap items-center gap-x-4 gap-y-2 border-t border-ink/10 bg-paper py-4">
                                <SubmitButton processing={processing} disabled={weighed.length === 0}>
                                    Simpan stok opname
                                </SubmitButton>
                                <p className="text-sm text-ink/60">
                                    {weighed.length} dari {products.length} produk ditimbang
                                    {totalDifference !== 0 &&
                                        `, selisih ${withSign(totalDifference, formatRupiah(Math.abs(totalDifference)))}`}
                                </p>
                            </div>
                        </>
                    )}
                </Form>
            )}
        </AppLayout>
    );
}

interface CountRowProps {
    product: Product;
    index: number;
    value: string;
    onChange: (value: string) => void;
    error?: string;
    needsRecount: boolean;
}

function CountRow({ product, index, value, onChange, error, needsRecount }: CountRowProps) {
    const field = (name: string) => `counts[${index}][${name}]`;
    const recorded = formatQuantity(product.sell_by, product.stock);

    return (
        <tr className={`align-top ${needsRecount ? 'bg-brick/[0.06]' : ''}`}>
            <td className="whitespace-normal">
                <span className="block pt-2 font-medium">{product.name}</span>
                <span className="block text-xs text-ink/60 sm:hidden">Tercatat {recorded}</span>
                {needsRecount && (
                    <span className="block text-xs text-brick">Stoknya berubah saat ditimbang. Timbang ulang.</span>
                )}
                <input type="hidden" name={field('product_id')} value={product.id} />
                <input type="hidden" name={field('recorded')} value={product.stock} />
            </td>
            <td className={WIDE_ONLY}>
                <span className="block pt-2">{recorded}</span>
            </td>
            <td>
                <TableNumberInput
                    name={field('counted')}
                    value={value}
                    onChange={(event) => onChange(event.target.value)}
                    min={0}
                    suffix={SCALE_UNITS[product.sell_by]}
                    error={error}
                    aria-label={`Hasil timbang ${product.name}`}
                />
                {value !== '' && (
                    <span className="mt-1 block text-xs sm:hidden">
                        <Difference product={product} counted={value} />
                    </span>
                )}
            </td>
            <td className={WIDE_ONLY}>
                <span className="block pt-2">
                    <Difference product={product} counted={value} />
                </span>
            </td>
        </tr>
    );
}

function Difference({ product, counted }: { product: Product; counted: string }) {
    if (counted === '') {
        return <span className="text-ink/40">—</span>;
    }

    const difference = Number(counted) - product.stock;
    if (difference === 0) {
        return <span className="text-ink/60">Cocok</span>;
    }

    const value = stockValue(product, difference);

    return (
        <span className={difference < 0 ? 'text-brick' : 'text-pine'}>
            {withSign(difference, formatQuantity(product.sell_by, Math.abs(difference)))}
            <span className="block text-xs">{withSign(value, formatRupiah(Math.abs(value)))}</span>
        </span>
    );
}

function withSign(amount: number, text: string): string {
    return `${amount < 0 ? '−' : '+'}${text}`;
}

// Products the server didn't save because they sold or restocked while being weighed.
function recountedIds(flashed: unknown): number[] {
    return Array.isArray(flashed) ? flashed : [];
}
