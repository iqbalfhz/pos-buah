import { Send } from 'lucide-react';
import type { FormEvent } from 'react';
import { useState } from 'react';

import Field from '@/components/Field';
import { buttonClass } from '@/lib/buttons';
import { whatsappLink, whatsappNumber } from '@/lib/whatsapp';

interface Props {
    label: string;
    name: string;
    /** Filled in at first. A changed number is used once and never saved. */
    defaultPhone?: string;
    button: string;
    message: string;
    className?: string;
}

/** Opens WhatsApp with the message typed in, for the cashier to send. Nothing is sent to the server. */
export default function WhatsAppSend({ label, name, defaultPhone = '', button, message, className = '' }: Props) {
    const [phone, setPhone] = useState(defaultPhone);
    const [error, setError] = useState<string>();

    function openChat(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();
        const number = whatsappNumber(phone);
        if (!number) {
            setError('Nomor HP belum benar. Contoh: 0812 3456 7890.');

            return;
        }

        setError(undefined);
        window.open(whatsappLink(number, message), '_blank', 'noopener,noreferrer');
    }

    return (
        <form onSubmit={openChat} noValidate className={`flex flex-col gap-3 ${className}`}>
            <Field
                label={label}
                name={name}
                type="tel"
                inputMode="tel"
                autoComplete="off"
                placeholder="0812 3456 7890"
                value={phone}
                onChange={(event) => setPhone(event.target.value)}
                error={error}
            />
            <button type="submit" className={buttonClass('secondary')}>
                <Send size={16} aria-hidden />
                {button}
            </button>
        </form>
    );
}
