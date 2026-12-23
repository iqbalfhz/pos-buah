import { CircleAlert } from 'lucide-react';
import type { ReactNode } from 'react';

interface Props {
    isFlagged: boolean;
    /** Read out after the text when flagged, since the color and icon alone say nothing to a screen reader. */
    label: string;
    children: ReactNode;
}

/** A value in brick with an icon when it's past what Pengaturan allow, as Perlu dicek also lists it. */
export default function FlaggedText({ isFlagged, label, children }: Props) {
    if (!isFlagged) {
        return <span className="text-ink/70">{children}</span>;
    }

    return (
        <span className="inline-flex items-center gap-1 font-medium text-brick">
            <CircleAlert size={14} aria-hidden />
            {children}
            <span className="sr-only">, {label}</span>
        </span>
    );
}
