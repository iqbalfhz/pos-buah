import type { ReactNode } from 'react';

interface Props {
    title: string;
    description?: string;
    children: ReactNode;
}

export default function FormSection({ title, description, children }: Props) {
    return (
        <section className="flex flex-col gap-5">
            <div>
                <h2 className="font-serif text-2xl">{title}</h2>
                {description && <p className="mt-1 text-sm text-ink/60">{description}</p>}
            </div>
            {children}
        </section>
    );
}
