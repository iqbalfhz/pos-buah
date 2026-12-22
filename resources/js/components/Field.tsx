import type { InputHTMLAttributes } from 'react';

interface Props extends InputHTMLAttributes<HTMLInputElement> {
    label: string;
    name: string;
    hint?: string;
    error?: string;
}

export default function Field({ label, name, hint, error, ...input }: Props) {
    return (
        <label className="flex flex-col gap-1.5">
            <span className="text-sm font-medium">{label}</span>
            <input
                name={name}
                aria-invalid={error ? true : undefined}
                className="rounded-md bg-ink/[0.06] px-4 py-3 outline-none focus:bg-ink/[0.09] focus:ring-2 focus:ring-pine/40"
                {...input}
            />
            {hint && <span className="text-sm text-ink/60">{hint}</span>}
            {error && <span className="text-sm text-brick">{error}</span>}
        </label>
    );
}
