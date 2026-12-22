import type { ReactNode } from 'react';

import { type ButtonVariant, buttonClass } from '@/lib/buttons';

interface Props {
    processing: boolean;
    busyLabel?: string;
    disabled?: boolean;
    variant?: ButtonVariant;
    children: ReactNode;
}

export default function SubmitButton({
    processing,
    busyLabel = 'Menyimpan...',
    disabled = false,
    variant = 'primary',
    children,
}: Props) {
    return (
        <button type="submit" disabled={processing || disabled} className={buttonClass(variant, true)}>
            {processing ? busyLabel : children}
        </button>
    );
}
