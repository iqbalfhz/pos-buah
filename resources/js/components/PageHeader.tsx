import { Link } from '@inertiajs/react';
import { ArrowLeft } from 'lucide-react';
import type { ReactNode } from 'react';

interface Props {
    title: string;
    description?: ReactNode;
    /** The page this one was opened from. */
    back?: { href: string; label: string };
    /** Buttons or filters, at the right of the title. */
    actions?: ReactNode;
}

export default function PageHeader({ title, description, back, actions }: Props) {
    return (
        <header className="mb-8 flex flex-wrap items-end justify-between gap-x-8 gap-y-5 print:hidden">
            <div className="max-w-2xl min-w-0">
                {back && (
                    <Link
                        href={back.href}
                        className="mb-3 inline-flex items-center gap-1.5 text-sm text-ink/60 transition-colors hover:text-ink"
                    >
                        <ArrowLeft size={16} aria-hidden />
                        {back.label}
                    </Link>
                )}
                <h1 className="font-serif text-4xl leading-tight sm:text-5xl">{title}</h1>
                {description && <div className="mt-2 text-ink/70">{description}</div>}
            </div>
            {actions && <div className="flex flex-wrap items-end gap-3">{actions}</div>}
        </header>
    );
}
