import { usePage } from '@inertiajs/react';
import { useEffect } from 'react';

/** Opens the print dialog for a receipt that was just saved, and says whether it did. Reopening it later doesn't. */
export function usePrintWhenSaved(): boolean {
    const shouldPrint = usePage().flash.print === true;

    useEffect(() => {
        if (shouldPrint) {
            window.print();
        }
    }, [shouldPrint]);

    return shouldPrint;
}
