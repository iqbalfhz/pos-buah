import { Form } from '@inertiajs/react';
import { Search } from 'lucide-react';
import type { ReactNode } from 'react';

interface Props {
    /** The list page the search reloads. */
    action: string;
    search: string;
    label: string;
    placeholder?: string;
    /** Hidden inputs that keep the rest of the page's filters. */
    children?: ReactNode;
}

/** Searches a list, by name unless told otherwise. The page filters on the server, so it runs on Enter. */
export default function SearchForm({
    action,
    search,
    label,
    placeholder = 'Cari nama, lalu tekan Enter',
    children,
}: Props) {
    return (
        <Form action={action} method="get" className="mb-6 max-w-md">
            <label className="relative block">
                <Search
                    size={18}
                    className="pointer-events-none absolute top-1/2 left-4 -translate-y-1/2 text-ink/40"
                    aria-hidden
                />
                <input
                    type="search"
                    name="search"
                    defaultValue={search}
                    placeholder={placeholder}
                    aria-label={label}
                    className="w-full rounded-full bg-ink/[0.06] py-3 pr-4 pl-11 outline-none focus:bg-ink/[0.09] focus:ring-2 focus:ring-pine/40"
                />
            </label>
            {children}
        </Form>
    );
}
