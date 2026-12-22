import { Form } from '@inertiajs/react';
import type { ReactNode } from 'react';

import Field from '@/components/Field';
import { buttonClass } from '@/lib/buttons';

interface Props {
    /** Where the form goes, with a GET request. */
    action: string;
    label: string;
    name: string;
    value: string;
    button: string;
    busyLabel?: string;
    /** Hidden inputs that keep the rest of the page's choices. */
    children?: ReactNode;
}

export default function DateFilter({ action, label, name, value, button, busyLabel = 'Memuat...', children }: Props) {
    return (
        <Form key={value} action={action} method="get" className="flex items-end gap-3">
            {({ processing }) => (
                <>
                    {children}
                    <Field label={label} name={name} type="date" defaultValue={value} required />
                    <button type="submit" disabled={processing} className={buttonClass('secondary', true)}>
                        {processing ? busyLabel : button}
                    </button>
                </>
            )}
        </Form>
    );
}
