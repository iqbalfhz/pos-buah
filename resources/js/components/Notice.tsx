import { CircleCheck, TriangleAlert } from 'lucide-react';
import type { ReactNode } from 'react';

interface Props {
    tone: 'good' | 'danger';
    className?: string;
    children: ReactNode;
}

export default function Notice({ tone, className = '', children }: Props) {
    const Icon = tone === 'good' ? CircleCheck : TriangleAlert;
    const colors = tone === 'good' ? 'bg-pine/10 text-pine' : 'bg-brick/10 text-brick';

    return (
        <div
            role={tone === 'good' ? 'status' : 'alert'}
            className={`flex gap-3 rounded-lg px-4 py-3 text-sm ${colors} ${className}`}
        >
            <Icon size={18} className="mt-px shrink-0" aria-hidden />
            <div className="min-w-0">{children}</div>
        </div>
    );
}
