import { formatRupiah } from '@/lib/products';

interface Props {
    debt: number;
    amount: string;
    onChange: (amount: string) => void;
    error?: string;
}

/** How much of a debt is paid now, with a button that fills in all of it. */
export default function DebtAmountField({ debt, amount, onChange, error }: Props) {
    return (
        <div className="flex flex-col gap-1.5">
            <label htmlFor="amount" className="text-sm font-medium">
                Jumlah dibayar (Rp)
            </label>
            <div className="flex gap-2">
                <input
                    id="amount"
                    type="number"
                    inputMode="numeric"
                    min={1}
                    max={debt}
                    name="amount"
                    value={amount}
                    onChange={(event) => onChange(event.target.value)}
                    aria-invalid={error ? true : undefined}
                    className="min-w-0 flex-1 rounded-md bg-ink/[0.06] px-4 py-3 tabular-nums outline-none focus:bg-ink/[0.09] focus:ring-2 focus:ring-pine/40"
                    required
                />
                <button
                    type="button"
                    onClick={() => onChange(String(debt))}
                    className="rounded-full px-4 text-sm font-medium text-pine hover:bg-pine/10"
                >
                    Lunas
                </button>
            </div>
            <DebtAfter debt={debt} amount={amount} />
            {error && <span className="text-sm text-brick">{error}</span>}
        </div>
    );
}

/** What is still owed once the amount typed is paid. */
function DebtAfter({ debt, amount }: { debt: number; amount: string }) {
    if (amount === '') {
        return <span className="text-sm text-ink/60">Boleh dicicil, paling banyak {formatRupiah(debt)}.</span>;
    }

    const debtAfter = debt - Number(amount);
    if (debtAfter < 0) {
        return <span className="text-sm text-brick">Lebih dari sisa utang {formatRupiah(debt)}.</span>;
    }

    return (
        <span className="text-sm text-ink/60">
            {debtAfter === 0 ? 'Utangnya lunas.' : `Sisa utang setelah ini ${formatRupiah(debtAfter)}.`}
        </span>
    );
}
