import Field from '@/components/Field';

/** The most the server accepts, about as long as apples kept cool stay good. */
const MAX_SHELF_LIFE_DAYS = 90;

interface Props {
    defaultValue?: number | null;
    error?: string;
}

/** Store days a product stays fresh, sent as `shelf_life_days`. */
export default function ShelfLifeField({ defaultValue = null, error }: Props) {
    return (
        <Field
            label="Tahan berapa hari"
            name="shelf_life_days"
            type="number"
            inputMode="numeric"
            min={1}
            max={MAX_SHELF_LIFE_DAYS}
            defaultValue={defaultValue ?? ''}
            hint="Stok yang sudah selama ini di toko masuk Perlu dicek. Kosongkan kalau tidak perlu diingatkan."
            error={error}
        />
    );
}
