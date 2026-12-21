import type { TextareaHTMLAttributes } from 'react';

interface Props extends TextareaHTMLAttributes<HTMLTextAreaElement> {
    label: string;
    name: string;
    error?: string;
}

export default function TextArea({ label, name, error, ...textarea }: Props) {
    return (
        <label className="flex flex-col gap-1.5">
            <span className="text-sm font-medium">{label}</span>
            <textarea
                name={name}
                aria-invalid={error ? true : undefined}
                className="rounded-md bg-ink/[0.06] px-4 py-3 outline-none focus:bg-ink/[0.09] focus:ring-2 focus:ring-pine/40"
                {...textarea}
            />
            {error && <span className="text-sm text-brick">{error}</span>}
        </label>
    );
}
