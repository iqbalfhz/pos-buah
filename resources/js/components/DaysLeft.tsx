import FlaggedText from '@/components/FlaggedText';
import { formatDaysLeft } from '@/lib/products';
import type { ProductStock } from '@/types';

/** How long a product's stock lasts. Nothing when there's no guess, like for a product nobody bought. */
export default function DaysLeft({ product }: { product: ProductStock }) {
    if (product.days_left === null) {
        return null;
    }

    return (
        <FlaggedText isFlagged={product.is_running_out} label="hampir habis">
            {formatDaysLeft(product.stock, product.days_left)}
        </FlaggedText>
    );
}
