import { Form } from '@inertiajs/react';
import { type KeyboardEvent, useRef, useState } from 'react';

import RadioPills from '@/components/RadioPills';
import SubmitButton from '@/components/SubmitButton';
import AppLayout from '@/layouts/AppLayout';
import { type PricedLine, priceCart } from '@/lib/pricing';
import { formatQuantity, formatRupiah, PRICE_UNITS, QUANTITY_UNITS } from '@/lib/products';
import { formatRounding, PAYMENT_LABELS } from '@/lib/sales';
import type { CashierProduct, PaymentMethod } from '@/types';

interface Props {
    products: CashierProduct[];
}

interface Line {
    key: number;
    product: CashierProduct;
    quantity: string;
}

const PAYMENT_OPTIONS = (['cash', 'qris', 'transfer'] as const).map((value) => ({
    value,
    label: PAYMENT_LABELS[value],
}));

export default function SalesCreate({ products }: Props) {
    const [search, setSearch] = useState('');
    const [lines, setLines] = useState<Line[]>([]);
    const [paymentMethod, setPaymentMethod] = useState<PaymentMethod>('cash');
    const [paidAmount, setPaidAmount] = useState('');
    const searchInput = useRef<HTMLInputElement>(null);
    const nextKey = useRef(0);

    const keyword = search.trim().toLowerCase();
    const matches = products.filter((product) => product.name.toLowerCase().includes(keyword));
    const cart = priceCart(lines.map((line) => ({ product: line.product, quantity: Number(line.quantity) })));

    function addLine(product: CashierProduct) {
        setLines([...lines, { key: nextKey.current++, product, quantity: '' }]);
        setSearch('');
    }

    function setQuantity(key: number, quantity: string) {
        setLines(lines.map((line) => (line.key === key ? { ...line, quantity } : line)));
    }

    function removeLine(key: number) {
        setLines(lines.filter((line) => line.key !== key));
    }

    function addFirstMatch(event: KeyboardEvent<HTMLInputElement>) {
        if (event.key === 'Enter' && keyword !== '' && matches.length > 0) {
            addLine(matches[0]);
        }
    }

    // Enter after a quantity goes back to the search for the next fruit instead of saving the sale.
    function returnToSearch(event: KeyboardEvent<HTMLInputElement>) {
        if (event.key === 'Enter') {
            event.preventDefault();
            searchInput.current?.focus();
        }
    }

    return (
        <AppLayout title="Kasir" wide>
            <div className="grid items-start gap-10 lg:grid-cols-[1fr_28rem]">
                <section>
                    <h1 className="font-serif text-4xl">Kasir</h1>
                    <input
                        ref={searchInput}
                        type="search"
                        value={search}
                        onChange={(event) => setSearch(event.target.value)}
                        onKeyDown={addFirstMatch}
                        placeholder="Cari buah atau paket, Enter untuk menambah"
                        aria-label="Cari produk"
                        className="mt-6 w-full rounded-md bg-ink/[0.06] px-4 py-3 outline-none focus:bg-ink/[0.09] focus:ring-2 focus:ring-pine/40"
                        autoFocus
                    />

                    {matches.length === 0 ? (
                        <p className="mt-6 text-ink/60">Tidak ada produk aktif bernama "{search.trim()}".</p>
                    ) : (
                        <ul className="mt-4 grid grid-cols-2 gap-2 sm:grid-cols-3">
                            {matches.map((product) => (
                                <li key={product.id}>
                                    <button
                                        type="button"
                                        onClick={() => addLine(product)}
                                        className="w-full rounded-md border border-ink/10 px-3 py-3 text-left transition-colors hover:border-pine/40 hover:bg-pine/5"
                                    >
                                        <span className="block font-medium">{product.name}</span>
                                        <span className="text-sm text-ink/60 tabular-nums">
                                            {formatRupiah(product.price)}/{PRICE_UNITS[product.sell_by]}
                                        </span>
                                    </button>
                                </li>
                            ))}
                        </ul>
                    )}
                </section>

                <Form
                    action="/sales"
                    method="post"
                    className="rounded-lg bg-white/60 p-6 ring-1 ring-ink/10 lg:sticky lg:top-6"
                >
                    {({ errors, processing }) => (
                        <>
                            <h2 className="font-serif text-2xl">Belanjaan</h2>
                            {errors.items && <p className="mt-2 text-sm text-brick">{errors.items}</p>}

                            {lines.length === 0 ? (
                                <p className="mt-4 text-sm text-ink/60">Pilih buah atau paket di sebelah kiri.</p>
                            ) : (
                                <ul className="mt-2">
                                    {lines.map((line, index) => (
                                        <CartRow
                                            key={line.key}
                                            line={line}
                                            index={index}
                                            priced={cart.lines[index]}
                                            errors={[
                                                errors[`items.${index}.product_id`],
                                                errors[`items.${index}.quantity`],
                                            ]}
                                            onQuantityChange={(quantity) => setQuantity(line.key, quantity)}
                                            onQuantityKeyDown={returnToSearch}
                                            onRemove={() => removeLine(line.key)}
                                        />
                                    ))}
                                </ul>
                            )}

                            <dl className="mt-4 grid grid-cols-[1fr_auto] gap-y-1 text-sm tabular-nums">
                                <dt className="text-ink/60">Jumlah</dt>
                                <dd className="text-right">{formatRupiah(cart.itemsTotal)}</dd>
                                <dt className="text-ink/60">Pembulatan</dt>
                                <dd className="text-right">{formatRounding(cart.total - cart.itemsTotal)}</dd>
                                <dt className="self-end pt-2 font-medium">Total</dt>
                                <dd className="pt-2 text-right font-serif text-4xl">{formatRupiah(cart.total)}</dd>
                            </dl>

                            <div className="mt-6 flex flex-col gap-4">
                                <RadioPills
                                    legend="Bayar dengan"
                                    name="payment_method"
                                    options={PAYMENT_OPTIONS}
                                    value={paymentMethod}
                                    onChange={setPaymentMethod}
                                    error={errors.payment_method}
                                />

                                {paymentMethod === 'cash' && (
                                    <CashPayment
                                        total={cart.total}
                                        paidAmount={paidAmount}
                                        onChange={setPaidAmount}
                                        error={errors.paid_amount}
                                    />
                                )}

                                <SubmitButton processing={processing} disabled={lines.length === 0}>
                                    Simpan dan cetak struk
                                </SubmitButton>
                            </div>
                        </>
                    )}
                </Form>
            </div>
        </AppLayout>
    );
}

interface CartRowProps {
    line: Line;
    index: number;
    priced: PricedLine;
    errors: (string | undefined)[];
    onQuantityChange: (quantity: string) => void;
    onQuantityKeyDown: (event: KeyboardEvent<HTMLInputElement>) => void;
    onRemove: () => void;
}

function CartRow({ line, index, priced, errors, onQuantityChange, onQuantityKeyDown, onRemove }: CartRowProps) {
    const { product, quantity } = line;
    const amount = Number(quantity);

    return (
        <li className="border-b border-ink/10 py-3">
            <input type="hidden" name={`items[${index}][product_id]`} value={product.id} />
            <div className="flex items-baseline justify-between gap-3">
                <span className="font-medium">{product.name}</span>
                <span className="tabular-nums">{formatRupiah(priced.subtotal)}</span>
            </div>

            <div className="mt-2 flex items-center gap-3 text-sm">
                <input
                    type="number"
                    inputMode="numeric"
                    min={1}
                    name={`items[${index}][quantity]`}
                    value={quantity}
                    onChange={(event) => onQuantityChange(event.target.value)}
                    onKeyDown={onQuantityKeyDown}
                    aria-label={`Jumlah ${product.name} dalam ${QUANTITY_UNITS[product.sell_by]}`}
                    className="w-28 rounded-md bg-ink/[0.06] px-3 py-2 tabular-nums outline-none focus:bg-ink/[0.09] focus:ring-2 focus:ring-pine/40"
                    autoFocus
                    required
                />
                <span className="text-ink/60">{QUANTITY_UNITS[product.sell_by]}</span>
                {product.sell_by === 'berat' && amount > 0 && (
                    <span className="text-ink/60">= {formatQuantity('berat', amount)}</span>
                )}
                <button type="button" onClick={onRemove} className="ml-auto text-ink/60 hover:text-brick">
                    Hapus
                </button>
            </div>

            <p className="mt-1 text-sm text-ink/60 tabular-nums">
                {formatRupiah(priced.price)}/{PRICE_UNITS[product.sell_by]}
                {priced.isWholesale && (
                    <span className="ml-2 rounded-full bg-pine/10 px-2 py-0.5 text-xs font-medium text-pine">
                        harga grosir
                    </span>
                )}
            </p>
            {errors.map(
                (error) =>
                    error && (
                        <p key={error} className="mt-1 text-sm text-brick">
                            {error}
                        </p>
                    ),
            )}
        </li>
    );
}

interface CashPaymentProps {
    total: number;
    paidAmount: string;
    onChange: (paidAmount: string) => void;
    error?: string;
}

function CashPayment({ total, paidAmount, onChange, error }: CashPaymentProps) {
    const change = Number(paidAmount) - total;

    return (
        <div className="flex flex-col gap-1.5">
            <label htmlFor="paid_amount" className="text-sm font-medium">
                Uang diterima (Rp)
            </label>
            <div className="flex gap-2">
                <input
                    id="paid_amount"
                    type="number"
                    inputMode="numeric"
                    min={0}
                    name="paid_amount"
                    value={paidAmount}
                    onChange={(event) => onChange(event.target.value)}
                    aria-invalid={error ? true : undefined}
                    className="min-w-0 flex-1 rounded-md bg-ink/[0.06] px-4 py-3 tabular-nums outline-none focus:bg-ink/[0.09] focus:ring-2 focus:ring-pine/40"
                    required
                />
                <button
                    type="button"
                    onClick={() => onChange(String(total))}
                    className="rounded-full px-4 text-sm font-medium text-pine hover:bg-pine/10"
                >
                    Uang pas
                </button>
            </div>
            {paidAmount !== '' &&
                (change >= 0 ? (
                    <p className="text-sm">
                        Kembalian <span className="font-medium tabular-nums">{formatRupiah(change)}</span>
                    </p>
                ) : (
                    <p className="text-sm text-brick">Uang kurang {formatRupiah(-change)}</p>
                ))}
            {error && <span className="text-sm text-brick">{error}</span>}
        </div>
    );
}
