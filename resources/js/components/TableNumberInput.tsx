import type { InputHTMLAttributes } from 'react';

interface Props extends InputHTMLAttributes<HTMLInputElement> {
    suffix: string;
    error?: string;
}

/** A number with its unit, small enough for a table cell. */
export default function TableNumberInput({ suffix, error, ...input }: Props) {
    return (
        <div className="flex flex-col gap-1">
            <span className="flex items-center gap-1.5">
                <input
                    type="number"
                    inputMode="numeric"
                    min={1}
                    aria-invalid={error ? true : undefined}
                    className={`w-32 rounded-md px-3 py-2 tabular-nums outline-none focus:ring-2 focus:ring-pine/40 ${
                        error ? 'bg-brick/10' : 'bg-ink/[0.06] focus:bg-ink/[0.09]'
                    }`}
                    {...input}
                />
                <span className="text-ink/50">{suffix}</span>
            </span>
            {error && <span className="max-w-48 whitespace-normal text-brick">{error}</span>}
        </div>
    );
}
