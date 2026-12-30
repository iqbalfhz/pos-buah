import { Form } from '@inertiajs/react';
import { MonitorSmartphone } from 'lucide-react';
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
import { saveOfflineSale, useOfflineSales } from '@/lib/offlineSales';
import { type PricedLine, priceCart } from '@/lib/pricing';
import { findProducts, formatQuantity, formatRupiah, MAX_RUPIAH, PRICE_UNITS, QUANTITY_UNITS } from '@/lib/products';
import { buttonClass } from '@/lib/buttons';
import { CASHIER_SCREEN, formatRounding, MONEY_OPTIONS, PAYMENT_LABELS } from '@/lib/sales';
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

const PAYMENT_OPTIONS = [...MONEY_OPTIONS, { value: 'bon' as const, label: PAYMENT_LABELS.bon }];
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

interface Line {
    key: number;
    product: CashierProduct;
    quantity: string;
    discount: string;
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
    const [paymentMethod, setPaymentMethod] = useState<PaymentMethod>('cash');
    const [paidAmount, setPaidAmount] = useState('');
    const [customerId, setCustomerId] = useState('');
    const searchInput = useRef<HTMLInputElement>(null);
    const nextKey = useRef(0);

    const matches = findProducts(products, search);
    const cartLines = lines.map((line) => ({
        product: line.product,
        quantity: Number(line.quantity),
        discount: Number(line.discount),
    }));
    const cart = priceCart(cartLines, settings.tax_percent);
    usePublishedCart(cartMessage(cartLines, cart));
    const discountLimit = cashier.role === 'pemilik' ? 100 : settings.max_discount_percent;
    const isOverDiscountLimit = cart.discount * 100 > cart.fullPrice * discountLimit;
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
            tax_percent: settings.tax_percent,
            tax: cart.tax,
            total: cart.total,
            items: lines.map(({ key, product, quantity, discount }, index) => ({
                id: key,
                product_id: product.id,
                product_name: product.name,
                sell_by: product.sell_by,
                price: cart.lines[index].price,
                quantity: Number(quantity),
                discount: Number(discount),
                subtotal: cart.lines[index].subtotal,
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

                        <dl className="mt-4 grid grid-cols-[1fr_auto] gap-y-1 text-sm tabular-nums">
                            <dt className="text-ink/60">Jumlah</dt>
                            <dd className="text-right">{formatRupiah(cart.itemsTotal)}</dd>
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
                            <RadioPills
                                legend="Bayar dengan"
                                name="payment_method"
                                options={canBon ? PAYMENT_OPTIONS : MONEY_OPTIONS}
                                value={paymentMethod}
                                onChange={setPaymentMethod}
                                hint={
                                    customers.length > 0 && isKeptHere
                                        ? 'Bon bisa dipakai lagi setelah transaksi yang tersimpan di PC terkirim.'
                                        : undefined
                                }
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
                                disabled={lines.length === 0 || isOverDiscountLimit || isOverBonLimit}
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
