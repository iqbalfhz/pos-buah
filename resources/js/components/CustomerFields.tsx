import Field from '@/components/Field';
import TextArea from '@/components/TextArea';
import { MAX_RUPIAH } from '@/lib/products';
import type { Customer } from '@/types';

interface Props {
    customer?: Customer;
    errors: Record<string, string>;
}

export default function CustomerFields({ customer, errors }: Props) {
    return (
        <>
            <Field
                label="Nama"
                name="name"
                defaultValue={customer?.name}
                maxLength={60}
                hint="Harus beda dari pelanggan lain, misalnya Bu Siti (warung)."
                error={errors.name}
                autoFocus={!customer}
                required
            />
            <Field
                label="Nomor HP (boleh kosong)"
                name="phone"
                type="tel"
                inputMode="tel"
                defaultValue={customer?.phone ?? ''}
                maxLength={30}
                error={errors.phone}
            />
            <TextArea
                label="Catatan (boleh kosong)"
                name="note"
                defaultValue={customer?.note ?? ''}
                maxLength={255}
                rows={2}
                error={errors.note}
            />
            <Field
                label="Batas utang (Rp)"
                name="debt_limit"
                type="number"
                inputMode="numeric"
                min={0}
                max={MAX_RUPIAH}
                defaultValue={customer?.debt_limit ?? ''}
                hint="Bon ditolak kalau sisa utangnya jadi lewat batas ini. Kosongkan kalau tanpa batas, isi 0 kalau tidak boleh bon."
                error={errors.debt_limit}
            />
        </>
    );
}
