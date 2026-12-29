import { Form } from '@inertiajs/react';
import { Plus, Printer } from 'lucide-react';
import { useState } from 'react';

import ButtonLink from '@/components/ButtonLink';
import DataTable from '@/components/DataTable';
import EmptyState from '@/components/EmptyState';
import FlaggedText from '@/components/FlaggedText';
import Notice from '@/components/Notice';
import PageHeader from '@/components/PageHeader';
import SubmitButton from '@/components/SubmitButton';
import TableNumberInput from '@/components/TableNumberInput';
import AppLayout from '@/layouts/AppLayout';
import { describeProfit, formatRupiah, PRICE_UNITS } from '@/lib/products';
import { formatStoreDay } from '@/lib/shifts';
import type { PricedProduct, SupplierPrice } from '@/types';

/** As many store days, today included, as the server compares suppliers over. */
const SUPPLIER_PRICE_DAYS = 30;

interface Props {
    products: PricedProduct[];
}

export default function PricesEdit({ products }: Props) {
    return (
        <AppLayout title="Harga" wide>
            <PageHeader
                title="Harga hari ini"
                description="Ubah harga yang perlu, lalu simpan sekali. Untung dihitung dari modal rata-rata, sama seperti di Laporan. Kosongkan kedua kolom grosir kalau buah itu tidak dijual grosir. Berat minimal grosir ditulis dalam gram, misalnya 5000 untuk 5 kg."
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
                <Form action="/prices" method="put" setDefaultsOnSuccess>
                    {({ errors, processing, isDirty }) => (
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
                                    {products.map((product, index) => (
                                        <PriceRow key={product.id} product={product} index={index} errors={errors} />
                                    ))}
                                </tbody>
                            </DataTable>

                            {/* Stays in reach while scrolling a long list of products. */}
                            <div className="sticky bottom-0 mt-6 flex items-center gap-4 border-t border-ink/10 bg-paper py-4">
                                <SubmitButton processing={processing}>Simpan semua harga</SubmitButton>
                                {/* Labels print the saved prices, so ones typed but not saved would be lost. */}
                                {isDirty ? (
                                    <p className="text-sm text-ink/60">Simpan dulu untuk mencetak label.</p>
                                ) : (
                                    <ButtonLink href="/price-labels" variant="secondary" icon={Printer}>
                                        Cetak label
                                    </ButtonLink>
                                )}
                                <p className="hidden text-sm text-ink/60 sm:block">{products.length} produk aktif</p>
                            </div>
                        </>
                    )}
                </Form>
            )}
        </AppLayout>
    );
}

interface PriceRowProps {
    product: PricedProduct;
    index: number;
    errors: Record<string, string>;
}

/** One product's prices, with what each leaves over cost while pemilik types. */
function PriceRow({ product, index, errors }: PriceRowProps) {
    const [price, setPrice] = useState(product.price);
    const [wholesalePrice, setWholesalePrice] = useState(product.wholesale_price ?? Number.NaN);
    const unit = PRICE_UNITS[product.sell_by];
    const field = (name: string) => `products[${index}][${name}]`;
    const error = (name: string) => errors[`products.${index}.${name}`];

    return (
        <tr className="align-top">
            <td>
                <span className="block pt-2 font-medium">{product.name}</span>
                <CostNotes product={product} />
                <input type="hidden" name={field('id')} value={product.id} />
            </td>
            <td>
                <TableNumberInput
                    name={field('price')}
                    defaultValue={product.price}
                    onChange={(event) => setPrice(event.target.valueAsNumber)}
                    suffix={`/${unit}`}
                    error={error('price')}
                    aria-label={`Harga eceran ${product.name}`}
                    required
                />
                <ProfitNote price={price} cost={product.avg_cost} unit={unit} />
            </td>
            {product.sell_by === 'berat' ? (
                <>
                    <td>
                        <TableNumberInput
                            name={field('wholesale_price')}
                            defaultValue={product.wholesale_price ?? ''}
                            onChange={(event) => setWholesalePrice(event.target.valueAsNumber)}
                            suffix="/kg"
                            error={error('wholesale_price')}
                            aria-label={`Harga grosir ${product.name}`}
                        />
                        <ProfitNote price={wholesalePrice} cost={product.avg_cost} unit="kg" />
                    </td>
                    <td>
                        <TableNumberInput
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
}

function CostNotes({ product }: { product: PricedProduct }) {
    const unit = PRICE_UNITS[product.sell_by];
    const purchase = product.last_purchase;

    return (
        <span className="mt-1 block text-xs whitespace-normal text-ink/60 sm:whitespace-nowrap">
            {product.avg_cost > 0 ? `Modal ${formatRupiah(product.avg_cost)}/${unit}` : 'Modal belum ada'}
            {purchase && (
                <span className="block">
                    Beli terakhir {formatRupiah(purchase.unit_cost)}/{unit}, {formatStoreDay(purchase.bought_at)}
                </span>
            )}
            {/* One supplier has nothing to compare with, and the line above already shows their price. */}
            {product.supplier_prices.length > 1 && <SupplierPrices prices={product.supplier_prices} unit={unit} />}
            {/* A new tab, so prices typed but not saved yet stay. */}
            <a
                href={`/products/${product.id}/prices`}
                target="_blank"
                rel="noopener"
                className="mt-1 block font-medium text-pine hover:underline"
            >
                Riwayat harga
            </a>
        </span>
    );
}

/** Cheapest first, as the server sends them. */
function SupplierPrices({ prices, unit }: { prices: SupplierPrice[]; unit: string }) {
    const cheapest = prices[0].unit_cost;

    return (
        <span className="mt-1 block">
            <span className="block text-ink/50">Pemasok {SUPPLIER_PRICE_DAYS} hari terakhir</span>
            {prices.map((price) => (
                // The darker name starts each supplier, where a phone wraps the line.
                <span key={`${price.supplier_name}-${price.bought_at}`} className="block">
                    <span className="text-ink">{price.supplier_name}</span>{' '}
                    <span className="whitespace-nowrap">
                        {formatRupiah(price.unit_cost)}/{unit},
                    </span>{' '}
                    <span className="whitespace-nowrap">{formatStoreDay(price.bought_at)}</span>
                    {price.unit_cost === cheapest && (
                        <span className="font-medium whitespace-nowrap text-pine"> · termurah</span>
                    )}
                </span>
            ))}
        </span>
    );
}

function ProfitNote({ price, cost, unit }: { price: number; cost: number; unit: string }) {
    const profit = describeProfit(price, cost, unit);
    if (profit === null) {
        return null;
    }

    return (
        <span className="mt-1 block text-xs">
            <FlaggedText isFlagged={profit.isLoss} label="di bawah modal">
                {profit.text}
            </FlaggedText>
        </span>
    );
}
