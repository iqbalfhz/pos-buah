import type { InputHTMLAttributes } from 'react';

import Field from '@/components/Field';

interface Props extends InputHTMLAttributes<HTMLInputElement> {
    label: string;
    error?: string;
}

/** The six-digit PIN a cashier logs in with while the store is offline. */
export default function PinField(props: Props) {
    return (
        <Field
            name="pin"
            type="password"
            inputMode="numeric"
            pattern="[0-9]{6}"
            maxLength={6}
            title="6 angka"
            autoComplete="off"
            {...props}
        />
    );
}
