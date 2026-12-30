import { Head, usePage } from '@inertiajs/react';
import { type ReactNode, type Ref, useEffect, useRef, useState } from 'react';

import {
    type DisplayLine,
    type DisplayScreen,
    nextScreen,
    onCustomerDisplayMessage,
    showOnCustomerDisplay,
} from '@/lib/customerDisplay';
import { formatRupiah } from '@/lib/products';
import { formatRounding, PAYMENT_LABELS } from '@/lib/sales';
import type { SharedProps } from '@/types';

/** Long enough to read the change, short enough to be gone before the next customer. */
const PAID_SHOWN_MS = 8_000;

type Cart = Extract<DisplayScreen, { kind: 'cart' }>;
type Paid = Extract<DisplayScreen, { kind: 'paid' }>;

interface Props {
    /** The receipt's last lines, shown while nobody is buying. */
    footer: string | null;
}

/** Faces the customer, in its own window. Everything on it comes from the cashier screen in this browser. */
export default function CustomerDisplayShow({ footer }: Props) {
    const { name } = usePage<SharedProps>().props;
    const [screen, setScreen] = useState<DisplayScreen>({ kind: 'idle' });

    useEffect(() => {
        const stop = onCustomerDisplayMessage((message) => setScreen((current) => nextScreen(current, message)));
        showOnCustomerDisplay({ kind: 'hello' });

        return stop;
    }, []);

    useEffect(() => {
        if (screen.kind !== 'paid') {
            return;
        }

        const timer = window.setTimeout(() => setScreen({ kind: 'idle' }), PAID_SHOWN_MS);

        return () => window.clearTimeout(timer);
    }, [screen]);

    return (
        <>
            <Head title="Layar pelanggan" />

            <div className="flex min-h-dvh flex-col bg-paper text-ink">
                {screen.kind === 'idle' ? (
                    <Welcome name={name} footer={footer} />
                ) : (
                    <>
                        <header className="bg-pine-deep px-6 py-4 font-serif text-2xl text-paper sm:px-10">
                            {name}
                        </header>
                        {screen.kind === 'cart' ? <CartScreen cart={screen} /> : <PaidScreen paid={screen} />}
                    </>
                )}
            </div>
        </>
    );
}

function Welcome({ name, footer }: { name: string; footer: string | null }) {
    return (
        <main className="flex flex-1 flex-col justify-center px-6 py-16 sm:px-16">
            <h1 className="font-serif text-5xl leading-tight sm:text-7xl">{name}</h1>
            {footer && <p className="mt-6 max-w-3xl text-xl whitespace-pre-line text-ink/60 sm:text-2xl">{footer}</p>}
        </main>
    );
}

function CartScreen({ cart }: { cart: Cart }) {
    const lastLine = useRef<HTMLLIElement>(null);
    const rounding = cart.total - cart.itemsTotal - cart.tax;

    // The newest fruit is the one the customer is watching.
    useEffect(() => {
        lastLine.current?.scrollIntoView({ block: 'nearest' });
    }, [cart.lines.length]);

    return (
        <main className="grid flex-1 lg:grid-cols-[minmax(0,1fr)_28rem]">
            <ul className="divide-y divide-ink/10 px-6 sm:px-10 lg:max-h-[calc(100dvh-4rem)] lg:overflow-y-auto">
                {cart.lines.map((line, index) => (
                    <CartLine key={index} line={line} ref={index === cart.lines.length - 1 ? lastLine : undefined} />
                ))}
            </ul>

            <section className="flex flex-col justify-end border-t border-ink/10 bg-white/60 px-6 py-8 sm:px-10 lg:border-t-0 lg:border-l">
                <dl className="text-lg text-ink/60 tabular-nums">
                    {(cart.tax > 0 || cart.cartDiscount > 0) && (
                        <Amount label="Jumlah">{formatRupiah(cart.itemsTotal + cart.cartDiscount)}</Amount>
                    )}
                    {cart.cartDiscount > 0 && <Amount label="Potongan">{formatRupiah(-cart.cartDiscount)}</Amount>}
                    {cart.tax > 0 && <Amount label="Pajak">{formatRupiah(cart.tax)}</Amount>}
                    {rounding !== 0 && <Amount label="Pembulatan">{formatRounding(rounding)}</Amount>}
                </dl>
                <p className="mt-4 text-xl font-medium">Total</p>
                <p className="font-serif text-6xl tabular-nums sm:text-7xl">{formatRupiah(cart.total)}</p>
            </section>
        </main>
    );
}

function CartLine({ line, ref }: { line: DisplayLine; ref?: Ref<HTMLLIElement> }) {
    return (
        <li ref={ref} className="flex items-baseline justify-between gap-6 py-5">
            <div>
                <p className="flex flex-wrap items-center gap-3 text-2xl font-medium">
                    {line.name}
                    {line.isMarkdown && (
                        <span className="rounded-full bg-brick/10 px-3 py-0.5 text-base font-medium text-brick">
                            Obral
                        </span>
                    )}
                </p>
                <p className="mt-1 text-lg text-ink/60 tabular-nums">
                    {line.quantity ? `${line.quantity} × ${line.price}` : line.price}
                </p>
                {line.discount > 0 && (
                    <p className="text-lg text-ink/60 tabular-nums">Diskon {formatRupiah(-line.discount)}</p>
                )}
            </div>
            <p className="text-2xl tabular-nums">{formatRupiah(line.subtotal)}</p>
        </li>
    );
}

function PaidScreen({ paid }: { paid: Paid }) {
    return (
        <main className="flex flex-1 flex-col justify-center px-6 py-16 sm:px-16">
            <h1 className="font-serif text-5xl sm:text-6xl">Terima kasih</h1>
            <dl className="mt-10 max-w-xl text-2xl tabular-nums">
                <Amount label="Total">{formatRupiah(paid.due)}</Amount>
                <PaidWith paid={paid} />
            </dl>
            {paid.method === 'cash' && (
                <div className="mt-8 border-t border-ink/20 pt-6">
                    <p className="text-2xl font-medium">Kembalian</p>
                    <p className="font-serif text-7xl text-pine tabular-nums sm:text-8xl">
                        {formatRupiah(paid.change)}
                    </p>
                </div>
            )}
        </main>
    );
}

/** Cash shows how much was handed over, other ways only which. A split payment shows both parts. */
function PaidWith({ paid }: { paid: Paid }) {
    if (paid.cashPart > 0) {
        return (
            <>
                <Amount label={PAYMENT_LABELS.cash}>{formatRupiah(paid.cashPart)}</Amount>
                <Amount label={PAYMENT_LABELS[paid.method]}>{formatRupiah(paid.due - paid.cashPart)}</Amount>
            </>
        );
    }

    return paid.method === 'cash' ? (
        <Amount label="Dibayar">{formatRupiah(paid.paid)}</Amount>
    ) : (
        <Amount label="Cara bayar">{PAYMENT_LABELS[paid.method]}</Amount>
    );
}

function Amount({ label, children }: { label: string; children: ReactNode }) {
    return (
        <div className="flex items-baseline justify-between gap-6 py-1">
            <dt>{label}</dt>
            <dd>{children}</dd>
        </div>
    );
}
