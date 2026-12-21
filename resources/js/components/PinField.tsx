import Field from '@/components/Field';

/** The six-digit PIN a cashier logs in with while the store is offline. */
export default function PinField({ label, error }: { label: string; error?: string }) {
    return (
        <Field
            label={label}
            name="pin"
            type="password"
            inputMode="numeric"
            pattern="[0-9]{6}"
            maxLength={6}
            title="6 angka"
            autoComplete="off"
            error={error}
        />
    );
}
