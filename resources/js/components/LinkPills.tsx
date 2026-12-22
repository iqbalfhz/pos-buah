import { Link } from '@inertiajs/react';

interface Option {
    href: string;
    label: string;
    isCurrent: boolean;
}

/** Links that look like one control, for picking how a page shows its list. */
export default function LinkPills({ label, options }: { label: string; options: Option[] }) {
    return (
        <nav aria-label={label} className="flex gap-1 rounded-full bg-ink/[0.06] p-1 text-sm">
            {options.map((option) => (
                <Link
                    key={option.href}
                    href={option.href}
                    aria-current={option.isCurrent ? 'page' : undefined}
                    className={`rounded-full px-4 py-2 font-medium transition-colors ${
                        option.isCurrent ? 'bg-ink text-paper' : 'text-ink/70 hover:text-ink'
                    }`}
                >
                    {option.label}
                </Link>
            ))}
        </nav>
    );
}
