import { Form } from '@inertiajs/react';
import { Plus, Printer } from 'lucide-react';
import { useState } from 'react';

import ButtonLink from '@/components/ButtonLink';
import DataTable from '@/components/DataTable';
import EmptyState from '@/components/EmptyState';
import Field from '@/components/Field';
import FlaggedText from '@/components/FlaggedText';
import Notice from '@/components/Notice';
import PageHeader from '@/components/PageHeader';
import Panel from '@/components/Panel';
import ProductSelect from '@/components/ProductSelect';
import Section from '@/components/Section';
import SubmitButton from '@/components/SubmitButton';
import TableNumberInput from '@/components/TableNumberInput';
import AppLayout from '@/layouts/AppLayout';
import { describeProfit, formatRupiah, PRICE_UNITS } from '@/lib/products';
import { formatStoreDay, formatStoreTime } from '@/lib/shifts';
import type { PricedProduct, RunningMarkdown, SupplierPrice } from '@/types';

/** As many store days, today included, as the server compares suppliers over. */
const SUPPLIER_PRICE_DAYS = 30;

interface Props {
    products: PricedProduct[];
    /** Obral set today that nobody ended. */
    markdowns: RunningMarkdown[];
}

export default function PricesEdit({ products, markdowns }: Props) {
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

            {products.length > 0 && <Markdowns products={products} markdowns={markdowns} />}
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
                    Beli terakhir {formatRupiah(purchase.unit_cost)}/{unit}
                    {purchase.includes_transport && ' termasuk ongkos'}, {formatStoreDay(purchase.bought_at)}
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

function Markdowns({ products, markdowns }: Props) {
    return (
        <Section
            title="Obral hari ini"
            description="Harga lebih murah untuk buah yang perlu cepat habis. Berlaku sampai hari ini selesai, atau sampai diakhiri. Kasir memakai yang lebih murah antara obral dan harga biasanya, termasuk grosir. Pesanan tetap memakai harga biasa."
        >
            <div className="grid items-start gap-8 lg:grid-cols-2">
                <MarkdownForm products={products} />
                {markdowns.length === 0 ? (
                    <EmptyState>Belum ada obral hari ini.</EmptyState>
                ) : (
                    <ul className="divide-y divide-ink/10 border-y border-ink/10">
                        {markdowns.map((markdown) => (
                            <MarkdownItem key={markdown.id} markdown={markdown} />
                        ))}
                    </ul>
                )}
            </div>
        </Section>
    );
}

function MarkdownForm({ products }: { products: PricedProduct[] }) {
    const [productId, setProductId] = useState('');
    const [price, setPrice] = useState(Number.NaN);
    const product = products.find((candidate) => String(candidate.id) === productId);

    return (
        <Panel title="Mulai obral">
            <Form
                action="/markdowns"
                method="post"
                resetOnSuccess
                onSuccess={() => setProductId('')}
                className="mt-5 flex flex-col gap-5"
            >
                {({ errors, processing }) => (
                    <>
                        <ProductSelect
                            label="Produk"
                            name="product_id"
                            products={products}
                            value={productId}
                            onChange={setProductId}
                            error={errors.product_id}
                        />
                        <div>
                            <Field
                                label={
                                    product
                                        ? `Harga obral per ${PRICE_UNITS[product.sell_by]} (Rp)`
                                        : 'Harga obral (Rp)'
                                }
                                name="price"
                                type="number"
                                inputMode="numeric"
                                min={1}
                                onChange={(event) => setPrice(event.target.valueAsNumber)}
                                hint={product && `Harga eceran ${formatRupiah(product.price)}.`}
                                error={errors.price}
                                required
                            />
                            {product && (
                                <ProfitNote price={price} cost={product.avg_cost} unit={PRICE_UNITS[product.sell_by]} />
                            )}
                        </div>
                        <SubmitButton processing={processing}>Mulai obral</SubmitButton>
                    </>
                )}
            </Form>
        </Panel>
    );
}

function MarkdownItem({ markdown }: { markdown: RunningMarkdown }) {
    const unit = PRICE_UNITS[markdown.sell_by];

    return (
        <li className="flex flex-wrap items-start justify-between gap-x-6 gap-y-3 py-4 text-sm">
            <div>
                <p className="font-medium">{markdown.product_name}</p>
                <p className="mt-1 tabular-nums">
                    <span className="font-medium text-brick">
                        {formatRupiah(markdown.price)}/{unit}
                    </span>{' '}
                    <span className="text-ink/60">dari {formatRupiah(markdown.usual_price)}</span>
                </p>
                <ProfitNote price={markdown.price} cost={markdown.avg_cost} unit={unit} />
                <p className="mt-1 text-ink/60">
                    Dimulai {markdown.created_by}, {formatStoreTime(markdown.created_at)}
                </p>
            </div>
            <Form action={`/markdowns/${markdown.id}`} method="delete">
                {({ errors, processing }) => (
                    <>
                        <SubmitButton processing={processing} busyLabel="Mengakhiri..." variant="secondary">
                            Akhiri obral
                        </SubmitButton>
                        {errors.markdown && <p className="mt-2 text-brick">{errors.markdown}</p>}
                    </>
                )}
            </Form>
        </li>
    );
}
