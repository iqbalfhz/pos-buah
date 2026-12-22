import { Link } from '@inertiajs/react';
import type { LucideIcon } from 'lucide-react';
import type { ComponentProps } from 'react';

import { type ButtonVariant, buttonClass } from '@/lib/buttons';

interface Props extends Omit<ComponentProps<typeof Link>, 'className'> {
    variant?: ButtonVariant;
    icon?: LucideIcon;
}

export default function ButtonLink({ variant = 'primary', icon: Icon, children, ...link }: Props) {
    return (
        <Link className={buttonClass(variant)} {...link}>
            {Icon && <Icon size={16} strokeWidth={2} aria-hidden />}
            {children}
        </Link>
    );
}
