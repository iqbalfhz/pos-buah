import { Form } from '@inertiajs/react';
import { Plus, Trash2 } from 'lucide-react';
import { useRef, useState } from 'react';

import ButtonLink from '@/components/ButtonLink';
import EmptyState from '@/components/EmptyState';
import Field from '@/components/Field';
import PageHeader from '@/components/PageHeader';
import ProductSelect from '@/components/ProductSelect';
import SubmitButton from '@/components/SubmitButton';
import AppLayout from '@/layouts/AppLayout';
import { buttonClass } from '@/lib/buttons';
import type { ProductOption } from '@/types';

const TITLE = 'Packing';
const DESCRIPTION =
    'Tulis total berat tiap buah untuk semua paket yang dibuat. Stok buah berkurang, stok paket bertambah, dan modal buah pindah ke paket.';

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

                        <fieldset className="flex flex-col gap-4 rounded-xl bg-white/70 p-5 ring-1 ring-ink/10">
                            <legend className="float-left mb-1 font-serif text-xl">Isi paket</legend>
                            {errors.fruits && <span className="text-sm text-brick">{errors.fruits}</span>}

                            {rows.map((row, index) => (
                                <div key={row.key} className="grid grid-cols-[1fr_8rem_auto] items-start gap-3">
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
        </AppLayout>
    );
}
