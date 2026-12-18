import type { ProductOption } from '@/types';

interface Props {
    label: string;
    name: string;
    products: ProductOption[];
    value: string;
    onChange: (productId: string) => void;
    error?: string;
}

export default function ProductSelect({ label, name, products, value, onChange, error }: Props) {
    return (
        <label className="flex flex-col gap-1.5">
            <span className="text-sm font-medium">{label}</span>
            <select
                name={name}
                value={value}
                onChange={(event) => onChange(event.target.value)}
                aria-invalid={error ? true : undefined}
                className="rounded-md bg-ink/[0.06] px-4 py-3 outline-none focus:bg-ink/[0.09] focus:ring-2 focus:ring-pine/40"
                required
            >
                <option value="" disabled>
                    Pilih produk
                </option>
                {products.map((product) => (
                    <option key={product.id} value={product.id}>
                        {product.name}
                    </option>
                ))}
            </select>
            {error && <span className="text-sm text-brick">{error}</span>}
        </label>
    );
}
