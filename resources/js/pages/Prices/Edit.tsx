import { Form, Link } from '@inertiajs/react';
import type { InputHTMLAttributes } from 'react';

import SubmitButton from '@/components/SubmitButton';
import AppLayout from '@/layouts/AppLayout';
import { PRICE_UNITS } from '@/lib/products';
import type { Product } from '@/types';

interface Props {
    products: Product[];
}

export default function PricesEdit({ products }: Props) {
    return (
        <AppLayout title="Harga">
            <h1 className="font-serif text-4xl">Harga hari ini</h1>
            <p className="mt-3 max-w-2xl text-ink/70">
                Ubah harga yang perlu, lalu simpan sekali. Kosongkan kedua kolom grosir kalau buah itu tidak dijual
                grosir. Berat minimal grosir ditulis dalam gram, misalnya 5000 untuk 5 kg.
            </p>

            {products.length === 0 ? (
                <p className="mt-10 text-ink/60">
                    Belum ada produk aktif.{' '}
                    <Link href="/products/create" className="font-medium text-pine hover:underline">
                        Tambah produk
                    </Link>
                </p>
            ) : (
                <Form action="/prices" method="put" className="mt-8">
                    {({ errors, processing }) => (
                        <>
                            {Object.keys(errors).length > 0 && (
                                <p className="mb-6 rounded-md bg-brick/10 px-4 py-3 text-sm text-brick">
                                    Belum ada harga yang disimpan. Perbaiki kolom yang ditandai merah, lalu simpan lagi.
                                </p>
                            )}

                            <table className="w-full text-left text-sm">
                                <thead className="border-b border-ink/15 text-ink/60">
                                    <tr>
                                        <th className="py-2 pr-4 font-medium">Produk</th>
                                        <th className="py-2 pr-4 font-medium">Harga eceran (Rp)</th>
                                        <th className="py-2 pr-4 font-medium">Harga grosir per kg (Rp)</th>
                                        <th className="py-2 font-medium">Grosir mulai (gram)</th>
                                    </tr>
                                </thead>
                                <tbody>
                                    {products.map((product, index) => {
                                        const field = (name: string) => `products[${index}][${name}]`;
                                        const error = (name: string) => errors[`products.${index}.${name}`];

                                        return (
                                            <tr key={product.id} className="border-b border-ink/10 align-top">
                                                <td className="py-3 pr-4 font-medium">
                                                    {product.name}
                                                    <input type="hidden" name={field('id')} value={product.id} />
                                                </td>
                                                <td className="py-3 pr-4">
                                                    <NumberInput
                                                        name={field('price')}
                                                        defaultValue={product.price}
                                                        suffix={`/${PRICE_UNITS[product.sell_by]}`}
                                                        error={error('price')}
                                                        aria-label={`Harga eceran ${product.name}`}
                                                        required
                                                    />
                                                </td>
                                                {product.sell_by === 'berat' ? (
                                                    <>
                                                        <td className="py-3 pr-4">
                                                            <NumberInput
                                                                name={field('wholesale_price')}
                                                                defaultValue={product.wholesale_price ?? ''}
                                                                suffix="/kg"
                                                                error={error('wholesale_price')}
                                                                aria-label={`Harga grosir ${product.name}`}
                                                            />
                                                        </td>
                                                        <td className="py-3">
                                                            <NumberInput
                                                                name={field('wholesale_min_gram')}
                                                                defaultValue={product.wholesale_min_gram ?? ''}
                                                                suffix="g"
                                                                error={error('wholesale_min_gram')}
                                                                aria-label={`Berat minimal grosir ${product.name}`}
                                                            />
                                                        </td>
                                                    </>
                                                ) : (
                                                    <td colSpan={2} className="py-3 text-ink/50">
                                                        Paket tidak dijual grosir
                                                    </td>
                                                )}
                                            </tr>
                                        );
                                    })}
                                </tbody>
                            </table>

                            <div className="mt-8">
                                <SubmitButton processing={processing}>Simpan semua harga</SubmitButton>
                            </div>
                        </>
                    )}
                </Form>
            )}
        </AppLayout>
    );
}

interface NumberInputProps extends InputHTMLAttributes<HTMLInputElement> {
    suffix: string;
    error?: string;
}

function NumberInput({ suffix, error, ...input }: NumberInputProps) {
    return (
        <div className="flex flex-col gap-1">
            <span className="flex items-center gap-1.5">
                <input
                    type="number"
                    inputMode="numeric"
                    min={1}
                    aria-invalid={error ? true : undefined}
                    className={`w-32 rounded-md px-3 py-2 tabular-nums outline-none focus:ring-2 focus:ring-pine/40 ${
                        error ? 'bg-brick/10' : 'bg-ink/[0.06] focus:bg-ink/[0.09]'
                    }`}
                    {...input}
                />
                <span className="text-ink/50">{suffix}</span>
            </span>
            {error && <span className="max-w-48 text-brick">{error}</span>}
        </div>
    );
}
