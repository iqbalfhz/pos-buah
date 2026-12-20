import type { ReactNode } from 'react';

interface Props {
    processing: boolean;
    busyLabel?: string;
    disabled?: boolean;
    children: ReactNode;
}

export default function SubmitButton({ processing, busyLabel = 'Menyimpan...', disabled = false, children }: Props) {
    return (
        <button
            type="submit"
            disabled={processing || disabled}
            className="rounded-full bg-pine px-6 py-3 font-medium text-paper transition-colors hover:bg-pine/90 disabled:opacity-60"
        >
            {processing ? busyLabel : children}
        </button>
    );
}
