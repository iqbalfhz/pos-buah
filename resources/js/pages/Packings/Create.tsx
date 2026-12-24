import { Form, Link } from '@inertiajs/react';
import { Plus, Trash2 } from 'lucide-react';
import { useRef, useState } from 'react';

import Badge from '@/components/Badge';
import ButtonLink from '@/components/ButtonLink';
import DataTable from '@/components/DataTable';
import EmptyState from '@/components/EmptyState';
import Field from '@/components/Field';
import PageHeader from '@/components/PageHeader';
import ProductSelect from '@/components/ProductSelect';
import Section from '@/components/Section';
import SubmitButton from '@/components/SubmitButton';
import AppLayout from '@/layouts/AppLayout';
import { buttonClass } from '@/lib/buttons';
import { describePackedFruit, formatQuantity, formatRupiah } from '@/lib/products';
import { formatStoreClock } from '@/lib/shifts';
import type { Packing, ProductOption } from '@/types';

const TITLE = 'Packing';
const DESCRIPTION =
    'Tulis total berat tiap buah untuk semua paket yang dibuat. Stok buah berkurang, stok paket bertambah, dan modal buah pindah ke paket.';
const WIDE_ONLY = 'hidden sm:table-cell';

interface Props {
    products: ProductOption[];
    /** Today's, newest first. */
    packings: Packing[];
}

interface FruitRow {
    key: number;
    productId: string;
}

const FIRST_ROW: FruitRow[] = [{ key: 0, productId: '' }];

export default function PackingsCreate({ products, packings }: Props) {
    const pakets = products.filter((product) => product.sell_by === 'paket');
    const fruits = products.filter((product) => product.sell_by === 'berat');

    const [paketId, setPaketId] = useState('');
    const [rows, setRows] = useState(FIRST_ROW);
    const nextKey = useRef(FIRST_ROW.length);

    function addRow() {
        setRows([...rows, { key: nextKey.current++, productId: '' }]);
    }

    function removeRow(key: number) {
        setRows(rows.filter((row) => row.key !== key));
    }

    function chooseFruit(key: number, productId: string) {
        setRows(rows.map((row) => (row.key === key ? { ...row, productId } : row)));
    }

    function resetChoices() {
        setPaketId('');
        setRows(FIRST_ROW);
    }

    if (pakets.length === 0) {
        return (
            <AppLayout title={TITLE}>
                <PageHeader title={TITLE} description={DESCRIPTION} />
                <EmptyState
                    action={
                        <ButtonLink href="/products/create" icon={Plus}>
                            Tambah produk paket
                        </ButtonLink>
                    }
                >
                    Belum ada produk paket yang aktif.
                </EmptyState>
            </AppLayout>
        );
    }

    return (
        <AppLayout title={TITLE}>
            <PageHeader title={TITLE} description={DESCRIPTION} />

            <Form
                action="/packings"
                method="post"
                resetOnSuccess
                onSuccess={resetChoices}
                className="flex max-w-xl flex-col gap-5"
            >
                {({ errors, processing }) => (
                    <>
                        <ProductSelect
                            label="Produk paket"
                            name="product_id"
                            products={pakets}
                            value={paketId}
                            onChange={setPaketId}
                            error={errors.product_id}
                        />
                        <Field
                            label="Jumlah paket"
                            name="quantity"
                            type="number"
                            inputMode="numeric"
                            min={1}
                            error={errors.quantity}
                            required
                        />

                        {/* A fieldset is never narrower than its content unless told, which pushed the page wide on a phone. */}
                        <fieldset className="flex min-w-0 flex-col gap-4 rounded-xl bg-white/70 p-5 ring-1 ring-ink/10">
                            <legend className="float-left mb-1 font-serif text-xl">Isi paket</legend>
                            {errors.fruits && <span className="text-sm text-brick">{errors.fruits}</span>}

                            {rows.map((row, index) => (
                                <div
                                    key={row.key}
                                    className="grid grid-cols-[minmax(0,1fr)_auto] items-start gap-3 sm:grid-cols-[minmax(0,1fr)_8rem_auto]"
                                >
                                    {/* On a phone the fruit takes its own line, so its name isn't cut off. */}
                                    <div className="col-span-2 sm:col-span-1">
                                        <ProductSelect
                                            label="Buah"
                                            name={`fruits[${index}][product_id]`}
                                            products={fruits}
                                            value={row.productId}
                                            onChange={(productId) => chooseFruit(row.key, productId)}
                                            error={errors[`fruits.${index}.product_id`]}
                                        />
                                    </div>
                                    <Field
                                        label="Berat (gram)"
                                        name={`fruits[${index}][grams]`}
                                        type="number"
                                        inputMode="numeric"
                                        min={1}
                                        error={errors[`fruits.${index}.grams`]}
                                        required
                                    />
                                    <button
                                        type="button"
                                        onClick={() => removeRow(row.key)}
                                        disabled={rows.length === 1}
                                        aria-label="Hapus buah ini"
                                        title="Hapus buah ini"
                                        className="mt-7 rounded-full p-3 text-ink/50 transition-colors hover:bg-brick/10 hover:text-brick disabled:invisible"
                                    >
                                        <Trash2 size={18} aria-hidden />
                                    </button>
                                </div>
                            ))}

                            <button type="button" onClick={addRow} className={`self-start ${buttonClass('secondary')}`}>
                                <Plus size={16} aria-hidden />
                                Tambah buah
                            </button>
                        </fieldset>

                        <SubmitButton processing={processing}>Catat packing</SubmitButton>
                    </>
                )}
            </Form>

            <Section
                title="Packing hari ini"
                description="Yang salah bisa dibatalkan dari rinciannya, selama masih hari ini."
            >
                {packings.length === 0 ? (
                    <EmptyState>Belum ada packing hari ini.</EmptyState>
                ) : (
                    <PackingTable packings={packings} />
                )}
            </Section>
        </AppLayout>
    );
}

/** Cancelled packings stay on the list, faded, so nothing disappears quietly. */
function PackingTable({ packings }: { packings: Packing[] }) {
    return (
        <DataTable>
            <thead>
                <tr>
                    <th>Paket</th>
                    <th className={WIDE_ONLY}>Isi</th>
                    <th className={WIDE_ONLY}>Dicatat</th>
                    <th className="text-right">Nilai</th>
                </tr>
            </thead>
            <tbody>
                {packings.map((packing) => (
                    <PackingRow key={packing.id} packing={packing} />
                ))}
            </tbody>
        </DataTable>
    );
}

function PackingRow({ packing }: { packing: Packing }) {
    const isCancelled = packing.cancelled_at !== null;
    const fruits = describePackedFruit(packing.fruits);
    const recorded = `${packing.user_name}, ${formatStoreClock(packing.created_at)}`;

    return (
        <tr className={isCancelled ? 'text-ink/45' : ''}>
            <td className="whitespace-normal">
                <span className="flex flex-wrap items-center gap-2">
                    <Link href={`/packings/${packing.id}`} className="font-medium text-pine hover:underline">
                        {packing.product_name}, {formatQuantity('paket', packing.quantity)}
                    </Link>
                    {isCancelled && <Badge tone="danger">Dibatalkan</Badge>}
                </span>
                <span className="block text-ink/60 sm:hidden">
                    {fruits && `${fruits} · `}
                    {recorded}
                </span>
            </td>
            <td className={`${WIDE_ONLY} whitespace-normal`}>{fruits}</td>
            <td className={WIDE_ONLY}>{recorded}</td>
            <td className={`text-right ${isCancelled ? 'line-through' : ''}`}>{formatRupiah(packing.cost)}</td>
        </tr>
    );
}
