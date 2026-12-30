import Field from '@/components/Field';

/** Four digits, the most the server accepts. */
const MAX_CODE = 9999;

interface Props {
    defaultValue?: number | null;
    error?: string;
}

/** The number typed at the cashier to add the product, sent as `code`. */
export default function QuickCodeField({ defaultValue = null, error }: Props) {
    return (
        <Field
            label="Kode cepat"
            name="code"
            type="number"
            inputMode="numeric"
            min={1}
            max={MAX_CODE}
            defaultValue={defaultValue ?? ''}
            hint="1 sampai 4 angka. Ketik di kasir lalu Enter untuk menambah produk ini. Boleh dikosongkan."
            error={error}
        />
    );
}
