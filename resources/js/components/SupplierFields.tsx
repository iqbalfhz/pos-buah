import Field from '@/components/Field';
import TextArea from '@/components/TextArea';
import type { Supplier } from '@/types';

interface Props {
    supplier?: Supplier;
    errors: Record<string, string>;
}

export default function SupplierFields({ supplier, errors }: Props) {
    return (
        <>
            <Field
                label="Nama"
                name="name"
                defaultValue={supplier?.name}
                maxLength={255}
                hint="Harus beda dari pemasok lain, misalnya Pak Darto (agen jeruk)."
                error={errors.name}
                autoFocus={!supplier}
                required
            />
            <Field
                label="Nomor HP (boleh kosong)"
                name="phone"
                type="tel"
                inputMode="tel"
                defaultValue={supplier?.phone ?? ''}
                maxLength={30}
                error={errors.phone}
            />
            <TextArea
                label="Catatan (boleh kosong)"
                name="note"
                defaultValue={supplier?.note ?? ''}
                maxLength={255}
                rows={2}
                error={errors.note}
            />
        </>
    );
}
