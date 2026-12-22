import { Link } from '@inertiajs/react';
import { ArrowRight } from 'lucide-react';
import type { ReactNode } from 'react';

interface Props {
    href: string;
    /** Adds an arrow, for links that lead to a bigger page. */
    icon?: boolean;
    children: ReactNode;
}

export default function TextLink({ href, icon = false, children }: Props) {
    return (
        <Link href={href} className="inline-flex items-center gap-1 text-sm font-medium text-pine hover:underline">
            {children}
            {icon && <ArrowRight size={14} aria-hidden />}
        </Link>
    );
}
