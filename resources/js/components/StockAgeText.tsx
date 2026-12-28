import FlaggedText from '@/components/FlaggedText';
import { formatStockAge } from '@/lib/products';
import type { ProductStock } from '@/types';

/** How old a product's oldest stock is. Nothing without stock, or when it's no longer sold. */
export default function StockAgeText({ product }: { product: ProductStock }) {
    if (product.stock_age === null) {
        return null;
    }

    return (
        <FlaggedText isFlagged={product.is_aging} label="sudah lama">
            {formatStockAge(product.sell_by, product.stock_age)}
        </FlaggedText>
    );
}
