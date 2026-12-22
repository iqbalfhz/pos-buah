import { Form } from '@inertiajs/react';
import { Plus } from 'lucide-react';
import type { InputHTMLAttributes } from 'react';

import ButtonLink from '@/components/ButtonLink';
import DataTable from '@/components/DataTable';
import EmptyState from '@/components/EmptyState';
import Notice from '@/components/Notice';
import PageHeader from '@/components/PageHeader';
import SubmitButton from '@/components/SubmitButton';
import AppLayout from '@/layouts/AppLayout';
import { PRICE_UNITS } from '@/lib/products';
import type { Product } from '@/types';

interface Props {
    products: Product[];
}

export default function PricesEdit({ products }: Props) {
    return (
        <AppLayout title="Harga" wide>
            <PageHeader
                title="Harga hari ini"
                description="Ubah harga yang perlu, lalu simpan sekali. Kosongkan kedua kolom grosir kalau buah itu tidak dijual grosir. Berat minimal grosir ditulis dalam gram, misalnya 5000 untuk 5 kg."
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
                <Form action="/prices" method="put">
                    {({ errors, processing }) => (
                        <>
                            {Object.keys(errors).length > 0 && (
                                <Notice tone="danger" className="mb-6">
                                    Belum ada harga yang disimpan. Perbaiki kolom yang ditandai merah, lalu simpan lagi.
                                </Notice>
                            )}

                            <DataTable>
                                <thead>
                                    <tr>
                                        <th>Produk</th>
                                        <th>Harga eceran (Rp)</th>
                                        <th>Harga grosir per kg (Rp)</th>
                                        <th>Grosir mulai (gram)</th>
                                    </tr>
                                </thead>
                                <tbody>
                                    {products.map((product, index) => {
                                        const field = (name: string) => `products[${index}][${name}]`;
                                        const error = (name: string) => errors[`products.${index}.${name}`];

                                        return (
                                            <tr key={product.id} className="align-top">
                                                <td className="font-medium">
                                                    <span className="block pt-2">{product.name}</span>
                                                    <input type="hidden" name={field('id')} value={product.id} />
                                                </td>
                                                <td>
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
                                                        <td>
                                                            <NumberInput
                                                                name={field('wholesale_price')}
                                                                defaultValue={product.wholesale_price ?? ''}
                                                                suffix="/kg"
                                                                error={error('wholesale_price')}
                                                                aria-label={`Harga grosir ${product.name}`}
                                                            />
                                                        </td>
                                                        <td>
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
                                                    <td colSpan={2} className="text-ink/50">
                                                        <span className="block pt-2">Paket tidak dijual grosir</span>
                                                    </td>
                                                )}
                                            </tr>
                                        );
                                    })}
                                </tbody>
                            </DataTable>

                            {/* Stays in reach while scrolling a long list of products. */}
                            <div className="sticky bottom-0 mt-6 flex items-center gap-4 border-t border-ink/10 bg-paper py-4">
                                <SubmitButton processing={processing}>Simpan semua harga</SubmitButton>
                                <p className="hidden text-sm text-ink/60 sm:block">{products.length} produk aktif</p>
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
            {error && <span className="max-w-48 whitespace-normal text-brick">{error}</span>}
        </div>
    );
}
