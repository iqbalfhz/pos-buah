import { Form } from '@inertiajs/react';
import { MonitorSmartphone, Pause } from 'lucide-react';
import { type KeyboardEvent, useEffect, useRef, useState } from 'react';

import RadioPills from '@/components/RadioPills';
import Receipt from '@/components/Receipt';
import SubmitButton from '@/components/SubmitButton';
import { bonRoom } from '@/lib/customers';
import {
    cartMessage,
    CUSTOMER_DISPLAY_URL,
    paidMessage,
    showOnCustomerDisplay,
    usePublishedCart,
} from '@/lib/customerDisplay';
import { type CartDraftLine, type HeldCart, holdCart, restoreLines, useHeldCarts } from '@/lib/heldCarts';
import { saveOfflineSale, useOfflineSales } from '@/lib/offlineSales';
import { type CartLine, type PricedLine, priceCart } from '@/lib/pricing';
import { findProducts, formatQuantity, formatRupiah, MAX_RUPIAH, PRICE_UNITS, QUANTITY_UNITS } from '@/lib/products';
import { buttonClass } from '@/lib/buttons';
import { CASHIER_SCREEN, formatRounding, MONEY_OPTIONS, PAYMENT_LABELS } from '@/lib/sales';
import { formatStoreClock } from '@/lib/shifts';
import type {
    BonCustomer,
    CashierProduct,
    CashierScreen,
    OfflineSale,
    OnDutyCashier,
    PaymentMethod,
    Settings,
} from '@/types';

/** With a bad connection a request can hang for minutes, so the sale is kept on this PC instead. */
const SAVE_TIMEOUT_MS = 10_000;

/** Cash first, and QRIS or transfer for the rest (bayar campuran). */
type PaymentChoice = PaymentMethod | 'split';
type RestMethod = 'qris' | 'transfer';

const MONEY_CHOICES = [...MONEY_OPTIONS, { value: 'split' as const, label: 'Campuran' }];
const PAYMENT_OPTIONS = [...MONEY_CHOICES, { value: 'bon' as const, label: PAYMENT_LABELS.bon }];
const REST_OPTIONS = MONEY_OPTIONS.filter((option): option is { value: RestMethod; label: string } => {
    return option.value !== 'cash';
});
/** Enough for "Ibu kerudung biru" and the like. */
const HELD_NAME_LENGTH = 40;
const BON_NEEDS_INTERNET =
    'Bon belum tersimpan karena internet bermasalah. Coba simpan lagi, atau pilih cara bayar lain.';

interface Props {
    screen: CashierScreen;
    cashier: OnDutyCashier;
    /** Keeps every sale on this PC first, for the screen that opens without internet. */
    isAlwaysOffline?: boolean;
    /** Who may bon. Left out without internet, because the server checks each customer's limit. */
    customers?: BonCustomer[];
}

interface Line extends CartDraftLine {
    key: number;
}

/** Sells fruit, and shows the receipt of a sale it had to keep on this PC. */
export default function Cashier(props: Props) {
    const [offlineSale, setOfflineSale] = useState<OfflineSale | null>(null);

    if (offlineSale) {
        return (
            <OfflineReceipt
                sale={offlineSale}
                settings={props.screen.settings}
                onNewSale={() => setOfflineSale(null)}
            />
        );
    }

    return <CashierForm {...props} onSoldOffline={setOfflineSale} />;
}

interface CashierFormProps extends Props {
    onSoldOffline: (sale: OfflineSale) => void;
}

function CashierForm({ screen, cashier, isAlwaysOffline = false, customers = [], onSoldOffline }: CashierFormProps) {
    const { products, settings, last_receipt } = screen;
    const isSending = useOfflineSales().some((sale) => sale.rejection === null);
    // Sales already waiting go first, so receipt numbers stay in order.
    const isKeptHere = isAlwaysOffline || isSending;
    const [uuid] = useState(() => crypto.randomUUID());
    const [offlineError, setOfflineError] = useState<string>();
    const saveTimer = useRef<number>(undefined);
    const [search, setSearch] = useState('');
    const [lines, setLines] = useState<Line[]>([]);
    const [paymentChoice, setPaymentChoice] = useState<PaymentChoice>('cash');
    const [restMethod, setRestMethod] = useState<RestMethod>('qris');
    const [paidAmount, setPaidAmount] = useState('');
    const [cashPart, setCashPart] = useState('');
    const [customerId, setCustomerId] = useState('');
    const [cartDiscount, setCartDiscount] = useState('');
    const [heldCarts, setHeldCarts] = useHeldCarts();
    // The name of the held cart on screen, kept when it is held again.
    const [cartName, setCartName] = useState('');
    const [droppedNotice, setDroppedNotice] = useState<string>();
    const searchInput = useRef<HTMLInputElement>(null);
    const nextKey = useRef(0);

    const isSplit = paymentChoice === 'split';
    const paymentMethod: PaymentMethod = isSplit ? restMethod : paymentChoice;
    const matches = findProducts(products, search);
    const cartLines = cartLinesOf(lines);
    const cart = priceCart(cartLines, settings.tax_percent, Number(cartDiscount));
    usePublishedCart(cartMessage(cartLines, cart));
    const discountLimit = cashier.role === 'pemilik' ? 100 : settings.max_discount_percent;
    const isOverDiscountLimit = (cart.discount + cart.cartDiscount) * 100 > cart.fullPrice * discountLimit;
    const beforeCartDiscount = cart.itemsTotal + cart.cartDiscount;
    const isOverCartDiscount = Number(cartDiscount) > beforeCartDiscount;
    // Waiting sales go first, and a bon can't wait on this PC.
    const canBon = customers.length > 0 && !isKeptHere;
    const bonCustomer = customers.find((customer) => String(customer.id) === customerId);
    const bonLeft = bonCustomer ? bonRoom(bonCustomer) : null;
    const isOverBonLimit = paymentMethod === 'bon' && bonLeft !== null && cart.total > bonLeft;

    function addLine(product: CashierProduct) {
        setLines([...lines, { key: nextKey.current++, product, quantity: '', discount: '' }]);
        setSearch('');
    }

    function changeLine(key: number, change: Partial<Pick<Line, 'quantity' | 'discount'>>) {
        setLines(lines.map((line) => (line.key === key ? { ...line, ...change } : line)));
    }

    function removeLine(key: number) {
        setLines(lines.filter((line) => line.key !== key));
    }

    /** Sets the cart on screen aside, for the cashier to serve someone else meanwhile. */
    function holdThisCart(name: string) {
        setHeldCarts([...heldCarts, holdCart(lines, name, new Date(), cartDiscount)]);
        showCart([], '', '');
        setDroppedNotice(undefined);
    }

    /** Brings a held cart back. One already on screen is held in its place. */
    function resumeCart(held: HeldCart) {
        const others = heldCarts.filter((cart) => cart.id !== held.id);
        const onScreen = lines.length > 0 ? [holdCart(lines, cartName, new Date(), cartDiscount)] : [];
        const restored = restoreLines(held, products);
        setHeldCarts([...others, ...onScreen]);
        showCart(restored.lines, held.name, held.cart_discount ?? '');
        setDroppedNotice(
            restored.dropped.length > 0
                ? `${restored.dropped.join(', ')} tidak dijual lagi, jadi dikeluarkan.`
                : undefined,
        );
    }

    function discardCart(held: HeldCart) {
        setHeldCarts(heldCarts.filter((cart) => cart.id !== held.id));
    }

    function showCart(next: CartDraftLine[], name: string, potongan: string) {
        setLines(next.map((line) => ({ ...line, key: nextKey.current++ })));
        setCartName(name);
        setCartDiscount(potongan);
        setPaidAmount('');
        setCashPart('');
        searchInput.current?.focus();
    }

    function addFirstMatch(event: KeyboardEvent<HTMLInputElement>) {
        if (event.key === 'Enter' && search.trim() !== '' && matches.length > 0) {
            addLine(matches[0]);
        }
    }

    // Enter after a quantity or discount goes back to the search for the next fruit instead of saving the sale.
    function returnToSearch(event: KeyboardEvent<HTMLInputElement>) {
        if (event.key === 'Enter') {
            event.preventDefault();
            searchInput.current?.focus();
        }
    }

    /** Bon needs the server, so it waits for the cashier to try again. Everything else is kept on this PC. */
    function saveWithoutServer() {
        if (paymentMethod === 'bon') {
            setOfflineError(BON_NEEDS_INTERNET);
            return;
        }

        void sellOffline();
    }

    /** Keeps the sale on this PC. If the server did save it but its answer got lost, the uuid stops a double sale. */
    async function sellOffline() {
        const problem = offlineProblem(cashier.shift, cart.total);
        if (problem !== null) {
            setOfflineError(problem);
            return;
        }

        const paid = paymentMethod === 'cash' ? Number(paidAmount) : cart.total;
        const draft = {
            uuid,
            offline_pass: cashier.offline_pass,
            shift_uuid: cashier.shift.uuid,
            created_at: new Date().toISOString(),
            cashier: cashier.name,
            payment_method: paymentMethod,
            paid_amount: paid,
            change_amount: paid - cart.total,
            ...(isSplit ? { cash_part: Number(cashPart) } : {}),
            tax_percent: settings.tax_percent,
            tax: cart.tax,
            cart_discount: cart.cartDiscount,
            total: cart.total,
            items: lines.map(({ key, product, quantity, discount }, index) => ({
                id: key,
                product_id: product.id,
                product_name: product.name,
                sell_by: product.sell_by,
                price: cart.lines[index].price,
                quantity: Number(quantity),
                discount: Number(discount),
                cart_discount: cart.lines[index].cartDiscount,
                subtotal: cart.lines[index].subtotal - cart.lines[index].cartDiscount,
                is_markdown: cart.lines[index].isMarkdown,
            })),
        };

        try {
            onSoldOffline(await saveOfflineSale(draft, last_receipt));
        } catch {
            setOfflineError('Transaksi belum tersimpan, karena penyimpanan di PC ini bermasalah. Coba lagi.');
        }
    }

    return (
        <div className="grid items-start gap-10 lg:grid-cols-[minmax(0,1fr)_22rem] lg:gap-6 xl:grid-cols-[minmax(0,1fr)_26rem] xl:gap-10">
            <section>
                <div className="flex flex-wrap items-center justify-between gap-3">
                    <h1 className="font-serif text-4xl">Kasir</h1>
                    <button type="button" onClick={openCustomerDisplay} className={buttonClass('secondary')}>
                        <MonitorSmartphone size={18} aria-hidden />
                        Layar pelanggan
                    </button>
                </div>
                <input
                    ref={searchInput}
                    type="search"
                    value={search}
                    onChange={(event) => setSearch(event.target.value)}
                    onKeyDown={addFirstMatch}
                    placeholder="Ketik nama atau kode, lalu Enter"
                    aria-label="Cari produk"
                    className="mt-6 w-full rounded-md bg-ink/[0.06] px-4 py-3 outline-none focus:bg-ink/[0.09] focus:ring-2 focus:ring-pine/40"
                    autoFocus
                />

                {matches.length === 0 ? (
                    <p className="mt-6 text-ink/60">Tidak ada produk aktif dengan nama atau kode "{search.trim()}".</p>
                ) : (
                    <ul className="mt-4 grid grid-cols-2 gap-2 sm:grid-cols-3 lg:grid-cols-2 xl:grid-cols-3">
                        {matches.map((product) => (
                            <li key={product.id}>
                                <button
                                    type="button"
                                    onClick={() => addLine(product)}
                                    className="w-full rounded-md border border-ink/10 px-3 py-3 text-left transition-colors hover:border-pine/40 hover:bg-pine/5"
                                >
                                    <span className="flex items-baseline justify-between gap-2">
                                        <span className="font-medium">{product.name}</span>
                                        {product.code !== null && (
                                            <span className="text-sm text-ink/50 tabular-nums">{product.code}</span>
                                        )}
                                    </span>
                                    <ProductPrice product={product} />
                                </button>
                            </li>
                        ))}
                    </ul>
                )}
            </section>

            <Form
                action="/sales"
                method="post"
                className="rounded-lg bg-white/60 p-6 ring-1 ring-ink/10 lg:sticky lg:top-24"
                invalidateCacheTags={CASHIER_SCREEN}
                onBefore={() => {
                    setOfflineError(undefined);
                    if (isKeptHere) {
                        saveWithoutServer();
                    }

                    return !isKeptHere;
                }}
                onCancelToken={({ cancel }) => {
                    saveTimer.current = window.setTimeout(cancel, SAVE_TIMEOUT_MS);
                }}
                onFinish={() => window.clearTimeout(saveTimer.current)}
                onCancel={saveWithoutServer}
                onNetworkError={() => {
                    saveWithoutServer();

                    return false;
                }}
            >
                {({ errors, processing }) => (
                    <>
                        <input type="hidden" name="uuid" value={uuid} />
                        {heldCarts.length > 0 && (
                            <HeldCartList
                                carts={heldCarts}
                                products={products}
                                taxPercent={settings.tax_percent}
                                onResume={resumeCart}
                                onDiscard={discardCart}
                            />
                        )}
                        <HoldControl
                            key={cartName}
                            canHold={lines.length > 0 && !processing}
                            name={cartName}
                            onHold={holdThisCart}
                        />
                        {droppedNotice && <p className="mt-2 text-sm text-brick">{droppedNotice}</p>}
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
                                            errors[`items.${index}.discount`],
                                        ]}
                                        canDiscount={discountLimit > 0}
                                        onQuantityChange={(quantity) => changeLine(line.key, { quantity })}
                                        onDiscountChange={(discount) => changeLine(line.key, { discount })}
                                        onAmountKeyDown={returnToSearch}
                                        onRemove={() => removeLine(line.key)}
                                    />
                                ))}
                            </ul>
                        )}

                        {lines.length > 0 && discountLimit > 0 && (
                            <CartDiscountField
                                value={cartDiscount}
                                onChange={setCartDiscount}
                                max={beforeCartDiscount}
                                onKeyDown={returnToSearch}
                                error={
                                    isOverCartDiscount ? 'Potongan lebih besar dari belanjaan.' : errors.cart_discount
                                }
                            />
                        )}

                        <dl className="mt-4 grid grid-cols-[1fr_auto] gap-y-1 text-sm tabular-nums">
                            <dt className="text-ink/60">Jumlah</dt>
                            <dd className="text-right">{formatRupiah(beforeCartDiscount)}</dd>
                            {cart.cartDiscount > 0 && (
                                <>
                                    <dt className="text-ink/60">Potongan</dt>
                                    <dd className="text-right">{formatRupiah(-cart.cartDiscount)}</dd>
                                </>
                            )}
                            {cart.tax > 0 && (
                                <>
                                    <dt className="text-ink/60">Pajak {settings.tax_percent}%</dt>
                                    <dd className="text-right">{formatRupiah(cart.tax)}</dd>
                                </>
                            )}
                            <dt className="text-ink/60">Pembulatan</dt>
                            <dd className="text-right">{formatRounding(cart.total - cart.itemsTotal - cart.tax)}</dd>
                            <dt className="self-end pt-2 font-medium">Total</dt>
                            <dd className="pt-2 text-right font-serif text-4xl">{formatRupiah(cart.total)}</dd>
                        </dl>

                        <div className="mt-6 flex flex-col gap-4">
                            {/* A split payment names its method below, so the choice itself isn't sent as one. */}
                            <RadioPills
                                legend="Bayar dengan"
                                name="payment_choice"
                                options={canBon ? PAYMENT_OPTIONS : MONEY_CHOICES}
                                value={paymentChoice}
                                onChange={setPaymentChoice}
                                hint={
                                    customers.length > 0 && isKeptHere
                                        ? 'Bon bisa dipakai lagi setelah transaksi yang tersimpan di PC terkirim.'
                                        : undefined
                                }
                                error={isSplit ? undefined : errors.payment_method}
                            />
                            {!isSplit && <input type="hidden" name="payment_method" value={paymentChoice} />}

                            {isSplit && (
                                <SplitPayment
                                    total={cart.total}
                                    cashPart={cashPart}
                                    onCashPartChange={setCashPart}
                                    restMethod={restMethod}
                                    onRestMethodChange={setRestMethod}
                                    errors={{ cashPart: errors.cash_part, restMethod: errors.payment_method }}
                                />
                            )}

                            {paymentMethod === 'cash' && (
                                <CashPayment
                                    total={cart.total}
                                    paidAmount={paidAmount}
                                    onChange={setPaidAmount}
                                    error={errors.paid_amount}
                                />
                            )}

                            {paymentMethod === 'bon' && canBon && (
                                <BonPayment
                                    customers={customers}
                                    customerId={customerId}
                                    onChange={setCustomerId}
                                    total={cart.total}
                                    error={errors.customer_id}
                                />
                            )}

                            {isOverDiscountLimit && (
                                <p className="text-sm text-brick">
                                    Diskon dari karyawan paling banyak {discountLimit}% dari belanjaan, yaitu{' '}
                                    {formatRupiah(Math.floor((cart.fullPrice * discountLimit) / 100))}.
                                </p>
                            )}
                            {offlineError && <p className="text-sm text-brick">{offlineError}</p>}
                            <SubmitButton
                                processing={processing}
                                disabled={
                                    lines.length === 0 || isOverDiscountLimit || isOverCartDiscount || isOverBonLimit
                                }
                            >
                                Simpan dan cetak struk
                            </SubmitButton>
                        </div>
                    </>
                )}
            </Form>
        </div>
    );
}

/** A window of its own, to drag onto the screen that faces the customer. */
function openCustomerDisplay() {
    window.open(CUSTOMER_DISPLAY_URL, 'customer-display', 'popup');
}

/** The cart as numbers, for pricing. A quantity still empty counts as nothing. */
function cartLinesOf(lines: CartDraftLine[]): CartLine[] {
    return lines.map((line) => ({
        product: line.product,
        quantity: Number(line.quantity),
        discount: Number(line.discount),
    }));
}

interface HoldControlProps {
    canHold: boolean;
    /** What the cart was called when it was held before. */
    name: string;
    onHold: (name: string) => void;
}

/** The cart's heading, with a button that holds the cart under a name the cashier may leave empty. */
function HoldControl({ canHold, name: heldName, onHold }: HoldControlProps) {
    // `null` while the cashier isn't naming the cart.
    const [name, setName] = useState<string | null>(null);

    function hold() {
        onHold(name ?? '');
        setName(null);
    }

    return (
        <div>
            <div className="flex items-center justify-between gap-3">
                <h2 className="font-serif text-2xl">Belanjaan</h2>
                {name === null && (
                    <button
                        type="button"
                        onClick={() => setName(heldName)}
                        disabled={!canHold}
                        className={buttonClass('secondary')}
                    >
                        <Pause size={16} aria-hidden />
                        Tahan
                    </button>
                )}
            </div>
            {name !== null && (
                <div className="mt-3 flex flex-col gap-2 rounded-md bg-ink/[0.04] p-3">
                    <label htmlFor="held-cart-name" className="text-sm font-medium">
                        Nama atau ciri pembeli, boleh kosong
                    </label>
                    <input
                        id="held-cart-name"
                        value={name}
                        onChange={(event) => setName(event.target.value)}
                        onKeyDown={(event) => {
                            if (event.key === 'Enter') {
                                event.preventDefault();
                                hold();
                            }
                        }}
                        placeholder="Ibu kerudung biru"
                        maxLength={HELD_NAME_LENGTH}
                        className="rounded-md bg-white px-3 py-2 outline-none focus:ring-2 focus:ring-pine/40"
                        autoFocus
                    />
                    <div className="flex flex-wrap gap-2">
                        <button type="button" onClick={hold} className={buttonClass()}>
                            Tahan belanjaan
                        </button>
                        <button
                            type="button"
                            onClick={() => setName(null)}
                            className="rounded-full px-4 text-sm font-medium text-pine hover:bg-pine/10"
                        >
                            Batal
                        </button>
                    </div>
                </div>
            )}
        </div>
    );
}

interface HeldCartListProps {
    carts: HeldCart[];
    products: CashierProduct[];
    taxPercent: number;
    onResume: (cart: HeldCart) => void;
    onDiscard: (cart: HeldCart) => void;
}

/** Held carts, priced as they would be if they came back now. */
function HeldCartList({ carts, products, taxPercent, onResume, onDiscard }: HeldCartListProps) {
    return (
        <section aria-labelledby="held-carts" className="mb-5 border-b border-ink/10 pb-4">
            <h2 id="held-carts" className="text-sm font-medium">
                Ditahan
            </h2>
            <ul className="mt-1 divide-y divide-ink/10">
                {carts.map((cart) => {
                    const name = cart.name || 'Tanpa nama';
                    const { lines } = restoreLines(cart, products);
                    const total = priceCart(cartLinesOf(lines), taxPercent, Number(cart.cart_discount ?? '')).total;

                    return (
                        <li key={cart.id} className="flex flex-wrap items-center justify-between gap-x-3 gap-y-1 py-2">
                            <div className="min-w-0">
                                <p className="truncate font-medium">{name}</p>
                                <p className="text-sm text-ink/60 tabular-nums">
                                    {formatStoreClock(cart.held_at)} · {lines.length} barang · {formatRupiah(total)}
                                </p>
                            </div>
                            <div className="flex gap-1">
                                <button
                                    type="button"
                                    onClick={() => onResume(cart)}
                                    className="rounded-full px-3 py-1.5 text-sm font-medium text-pine hover:bg-pine/10"
                                >
                                    Lanjutkan
                                </button>
                                <button
                                    type="button"
                                    onClick={() => onDiscard(cart)}
                                    aria-label={`Hapus belanjaan ${name}`}
                                    className="rounded-full px-3 py-1.5 text-sm text-ink/60 hover:bg-brick/10 hover:text-brick"
                                >
                                    Hapus
                                </button>
                            </div>
                        </li>
                    );
                })}
            </ul>
        </section>
    );
}

interface CartDiscountFieldProps {
    value: string;
    onChange: (cartDiscount: string) => void;
    /** What the lines come to before it. */
    max: number;
    onKeyDown: (event: KeyboardEvent<HTMLInputElement>) => void;
    error?: string;
}

/** Rupiah off the whole receipt, behind a button like each line's discount. */
function CartDiscountField({ value, onChange, max, onKeyDown, error }: CartDiscountFieldProps) {
    const [isOpen, setIsOpen] = useState(false);

    if (!isOpen && value === '') {
        return (
            <button
                type="button"
                onClick={() => setIsOpen(true)}
                className="mt-3 text-sm font-medium text-pine hover:underline"
            >
                Potongan per struk
            </button>
        );
    }

    return (
        <div className="mt-3 flex flex-col gap-1">
            <label className="flex items-center gap-3 text-sm">
                <input
                    type="number"
                    inputMode="numeric"
                    min={0}
                    max={max}
                    name="cart_discount"
                    value={value}
                    onChange={(event) => onChange(event.target.value)}
                    onKeyDown={onKeyDown}
                    aria-label="Potongan per struk dalam rupiah"
                    aria-invalid={error ? true : undefined}
                    className="w-28 rounded-md bg-ink/[0.06] px-3 py-2 tabular-nums outline-none focus:bg-ink/[0.09] focus:ring-2 focus:ring-pine/40"
                    autoFocus
                />
                <span className="text-ink/60">rupiah potongan per struk, sebelum pajak</span>
            </label>
            {error && <p className="text-sm text-brick">{error}</p>}
        </div>
    );
}

interface SplitPaymentProps {
    total: number;
    cashPart: string;
    onCashPartChange: (cashPart: string) => void;
    restMethod: RestMethod;
    onRestMethodChange: (method: RestMethod) => void;
    errors: { cashPart?: string; restMethod?: string };
}

/** The cash handed over, and QRIS or transfer for what it leaves. There's no change. */
function SplitPayment({
    total,
    cashPart,
    onCashPartChange,
    restMethod,
    onRestMethodChange,
    errors,
}: SplitPaymentProps) {
    const rest = total - Number(cashPart);

    return (
        <div className="flex flex-col gap-4">
            <div className="flex flex-col gap-1.5">
                <label htmlFor="cash_part" className="text-sm font-medium">
                    Uang cash diterima (Rp)
                </label>
                <input
                    id="cash_part"
                    type="number"
                    inputMode="numeric"
                    min={1}
                    max={total - 1}
                    name="cash_part"
                    value={cashPart}
                    onChange={(event) => onCashPartChange(event.target.value)}
                    aria-invalid={errors.cashPart ? true : undefined}
                    className="rounded-md bg-ink/[0.06] px-4 py-3 tabular-nums outline-none focus:bg-ink/[0.09] focus:ring-2 focus:ring-pine/40"
                    required
                />
                {errors.cashPart && <span className="text-sm text-brick">{errors.cashPart}</span>}
            </div>
            <RadioPills
                legend="Sisanya lewat"
                name="payment_method"
                options={REST_OPTIONS}
                value={restMethod}
                onChange={onRestMethodChange}
                error={errors.restMethod}
            />
            {cashPart !== '' &&
                (rest > 0 ? (
                    <p className="text-sm">
                        {PAYMENT_LABELS[restMethod]}{' '}
                        <span className="font-medium tabular-nums">{formatRupiah(rest)}</span>
                    </p>
                ) : (
                    <p className="text-sm text-brick">Uang cash sudah cukup. Pilih Tunai.</p>
                ))}
        </div>
    );
}

/** Why this sale can't be kept on the PC, or `null` when it can. */
function offlineProblem(shift: OnDutyCashier['shift'], total: number): string | null {
    if (shift.ends_at && Date.now() >= Date.parse(shift.ends_at)) {
        return 'Shift 1 sudah selesai jam 15.00. Login dengan PIN untuk membuka Shift 2.';
    }

    return total > MAX_RUPIAH ? 'Jumlahnya terlalu besar. Periksa lagi angkanya.' : null;
}

interface OfflineReceiptProps {
    sale: OfflineSale;
    settings: Settings;
    onNewSale: () => void;
}

function OfflineReceipt({ sale, settings, onNewSale }: OfflineReceiptProps) {
    useEffect(() => {
        showOnCustomerDisplay(paidMessage(sale));
        window.print();
    }, [sale]);

    return (
        <div className="flex flex-wrap items-start gap-10">
            <Receipt
                sale={sale}
                items={sale.items}
                itemsTotal={sale.items.reduce((sum, item) => sum + item.subtotal, 0)}
                cashier={sale.cashier}
                settings={settings}
            />

            <div className="flex flex-col items-start gap-3 print:hidden">
                <button
                    type="button"
                    onClick={onNewSale}
                    className="rounded-full bg-pine px-6 py-3 font-medium text-paper transition-colors hover:bg-pine/90"
                    autoFocus
                >
                    Transaksi baru
                </button>
                <button
                    type="button"
                    onClick={() => window.print()}
                    className="rounded-full px-6 py-3 font-medium text-pine hover:bg-pine/10"
                >
                    Cetak ulang
                </button>
                <p className="max-w-xs text-sm text-ink/60">
                    Transaksi ini tersimpan di PC. Kalau perlu dibatalkan, tunggu sampai terkirim, lalu buka dari
                    Riwayat.
                </p>
            </div>
        </div>
    );
}

/** Obral leads, with the usual price struck through, so the cashier sees the cheaper one first. */
function ProductPrice({ product }: { product: CashierProduct }) {
    const unit = PRICE_UNITS[product.sell_by];

    if (product.markdown_price === null) {
        return (
            <span className="text-sm text-ink/60 tabular-nums">
                {formatRupiah(product.price)}/{unit}
            </span>
        );
    }

    return (
        <span className="text-sm tabular-nums">
            <span className="font-medium text-brick">Obral {formatRupiah(product.markdown_price)}</span>
            <span className="text-ink/60">/{unit}</span> <s className="text-ink/45">{formatRupiah(product.price)}</s>
        </span>
    );
}

interface CartRowProps {
    line: Line;
    index: number;
    priced: PricedLine;
    errors: (string | undefined)[];
    canDiscount: boolean;
    onQuantityChange: (quantity: string) => void;
    onDiscountChange: (discount: string) => void;
    onAmountKeyDown: (event: KeyboardEvent<HTMLInputElement>) => void;
    onRemove: () => void;
}

function CartRow(props: CartRowProps) {
    const { line, index, priced, errors, canDiscount } = props;
    const { onQuantityChange, onDiscountChange, onAmountKeyDown, onRemove } = props;
    const { product, quantity, discount } = line;
    const amount = Number(quantity);
    const [isDiscounting, setIsDiscounting] = useState(false);

    return (
        <li className="border-b border-ink/10 py-3">
            <input type="hidden" name={`items[${index}][product_id]`} value={product.id} />
            <div className="flex items-baseline justify-between gap-3">
                <span className="font-medium">{product.name}</span>
                <span className="tabular-nums">
                    {priced.subtotal < priced.fullPrice && (
                        <s className="mr-2 text-sm text-ink/50">{formatRupiah(priced.fullPrice)}</s>
                    )}
                    {formatRupiah(priced.subtotal)}
                </span>
            </div>

            <div className="mt-2 flex items-center gap-3 text-sm">
                <input
                    type="number"
                    inputMode="numeric"
                    min={1}
                    name={`items[${index}][quantity]`}
                    value={quantity}
                    onChange={(event) => onQuantityChange(event.target.value)}
                    onKeyDown={onAmountKeyDown}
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

            <div className="mt-1 flex items-baseline justify-between gap-3 text-sm">
                <p className="text-ink/60 tabular-nums">
                    {formatRupiah(priced.price)}/{PRICE_UNITS[product.sell_by]}
                    {priced.isWholesale && (
                        <span className="ml-2 rounded-full bg-pine/10 px-2 py-0.5 text-xs font-medium text-pine">
                            harga grosir
                        </span>
                    )}
                    {priced.isMarkdown && (
                        <span className="ml-2 rounded-full bg-brick/10 px-2 py-0.5 text-xs font-medium text-brick">
                            obral
                        </span>
                    )}
                </p>
                {canDiscount && !isDiscounting && (
                    <button
                        type="button"
                        onClick={() => setIsDiscounting(true)}
                        aria-label={`Beri diskon ${product.name}`}
                        className="font-medium text-pine hover:underline"
                    >
                        Diskon
                    </button>
                )}
            </div>
            {isDiscounting && (
                <label className="mt-2 flex items-center gap-3 text-sm">
                    <input
                        type="number"
                        inputMode="numeric"
                        min={0}
                        max={priced.fullPrice}
                        name={`items[${index}][discount]`}
                        value={discount}
                        onChange={(event) => onDiscountChange(event.target.value)}
                        onKeyDown={onAmountKeyDown}
                        aria-label={`Diskon ${product.name} dalam rupiah`}
                        className="w-28 rounded-md bg-ink/[0.06] px-3 py-2 tabular-nums outline-none focus:bg-ink/[0.09] focus:ring-2 focus:ring-pine/40"
                        autoFocus
                    />
                    <span className="text-ink/60">rupiah diskon</span>
                </label>
            )}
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

interface BonPaymentProps {
    customers: BonCustomer[];
    customerId: string;
    onChange: (customerId: string) => void;
    total: number;
    error?: string;
}

function BonPayment({ customers, customerId, onChange, total, error }: BonPaymentProps) {
    const customer = customers.find((option) => String(option.id) === customerId);

    return (
        <label className="flex flex-col gap-1.5">
            <span className="text-sm font-medium">Pelanggan</span>
            <select
                name="customer_id"
                value={customerId}
                onChange={(event) => onChange(event.target.value)}
                aria-invalid={error ? true : undefined}
                className="rounded-md bg-ink/[0.06] px-4 py-3 outline-none focus:bg-ink/[0.09] focus:ring-2 focus:ring-pine/40"
                required
            >
                <option value="" disabled>
                    Pilih pelanggan
                </option>
                {customers.map((option) => (
                    <option key={option.id} value={option.id}>
                        {option.name}
                    </option>
                ))}
            </select>
            {customer && <BonStanding customer={customer} total={total} />}
            {error && <span className="text-sm text-brick">{error}</span>}
        </label>
    );
}

/** What the customer owes now and after this sale, or how far the sale is over their limit. */
function BonStanding({ customer, total }: { customer: BonCustomer; total: number }) {
    const left = bonRoom(customer);
    if (left !== null && total > left) {
        return (
            <span className="text-sm text-brick">
                Lewat batas utang. {customer.name} masih bisa bon {formatRupiah(left)}.
            </span>
        );
    }

    const limit = customer.debt_limit === null ? 'tanpa batas' : `batas ${formatRupiah(customer.debt_limit)}`;

    return (
        <span className="text-sm text-ink/60 tabular-nums">
            Sisa utang {formatRupiah(customer.debt)}, {limit}. Setelah ini jadi {formatRupiah(customer.debt + total)}.
        </span>
    );
}

interface CashPaymentProps {
    total: number;
    paidAmount: string;
    onChange: (paidAmount: string) => void;
    error?: string;
}

/** Cash taken for a total, with the change or what's missing. */
export function CashPayment({ total, paidAmount, onChange, error }: CashPaymentProps) {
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
                    min={total}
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
