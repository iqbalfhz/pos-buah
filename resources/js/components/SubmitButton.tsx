import type { ReactNode } from 'react';

interface Props {
    processing: boolean;
    busyLabel?: string;
    children: ReactNode;
}

export default function SubmitButton({ processing, busyLabel = 'Menyimpan...', children }: Props) {
    return (
        <button
            type="submit"
            disabled={processing}
            className="rounded-full bg-pine px-6 py-3 font-medium text-paper transition-colors hover:bg-pine/90 disabled:opacity-60"
        >
            {processing ? busyLabel : children}
        </button>
    );
}
