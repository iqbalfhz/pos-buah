import { Form, Link } from '@inertiajs/react';
import { useRef, useState } from 'react';

import Field from '@/components/Field';
import ProductSelect from '@/components/ProductSelect';
import SubmitButton from '@/components/SubmitButton';
import AppLayout from '@/layouts/AppLayout';
import type { ProductOption } from '@/types';

interface Props {
    products: ProductOption[];
}

interface FruitRow {
    key: number;
    productId: string;
}

const FIRST_ROW: FruitRow[] = [{ key: 0, productId: '' }];

export default function PackingsCreate({ products }: Props) {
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
            <AppLayout title="Packing">
                <h1 className="font-serif text-4xl">Packing</h1>
                <p className="mt-6 text-ink/60">
                    Belum ada produk paket yang aktif.{' '}
                    <Link href="/products/create" className="font-medium text-pine hover:underline">
                        Tambah produk paket
                    </Link>
                </p>
            </AppLayout>
        );
    }

    return (
        <AppLayout title="Packing">
            <h1 className="font-serif text-4xl">Packing</h1>
            <p className="mt-3 max-w-xl text-ink/70">
                Tulis total berat tiap buah untuk semua paket yang dibuat. Stok buah berkurang, stok paket bertambah,
                dan modal buah pindah ke paket.
            </p>

            <Form
                action="/packings"
                method="post"
                resetOnSuccess
                onSuccess={resetChoices}
                className="mt-8 flex max-w-xl flex-col gap-5"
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

                        <fieldset className="flex flex-col gap-4 border-t border-ink/10 pt-5">
                            <legend className="sr-only">Isi paket</legend>
                            {errors.fruits && <span className="text-sm text-brick">{errors.fruits}</span>}

                            {rows.map((row, index) => (
                                <div key={row.key} className="grid grid-cols-[1fr_9rem_auto] items-start gap-3">
                                    <ProductSelect
                                        label="Buah"
                                        name={`fruits[${index}][product_id]`}
                                        products={fruits}
                                        value={row.productId}
                                        onChange={(productId) => chooseFruit(row.key, productId)}
                                        error={errors[`fruits.${index}.product_id`]}
                                    />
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
                                        className="mt-7 rounded-full px-3 py-3 text-sm text-ink/60 hover:bg-ink/[0.06] hover:text-brick disabled:invisible"
                                    >
                                        Hapus
                                    </button>
                                </div>
                            ))}

                            <button
                                type="button"
                                onClick={addRow}
                                className="self-start rounded-full bg-ink/[0.06] px-4 py-2 text-sm font-medium hover:bg-ink/[0.1]"
                            >
                                Tambah buah
                            </button>
                        </fieldset>

                        <SubmitButton processing={processing}>Catat packing</SubmitButton>
                    </>
                )}
            </Form>
        </AppLayout>
    );
}
