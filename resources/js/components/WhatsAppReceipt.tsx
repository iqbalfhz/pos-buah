import { Send } from 'lucide-react';
import type { FormEvent } from 'react';
import { useState } from 'react';

import Field from '@/components/Field';
import { buttonClass } from '@/lib/buttons';
import type { ReceiptContent } from '@/lib/whatsapp';
import { receiptText, whatsappLink, whatsappNumber } from '@/lib/whatsapp';

/** Opens WhatsApp with the receipt typed in, for the cashier to send. Nothing is sent to the server. */
export default function WhatsAppReceipt(receipt: ReceiptContent) {
    const [phone, setPhone] = useState('');
    const [error, setError] = useState<string>();

    function openChat(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();
        const number = whatsappNumber(phone);
        if (!number) {
            setError('Nomor HP belum benar. Contoh: 0812 3456 7890.');

            return;
        }

        setError(undefined);
        window.open(whatsappLink(number, receiptText(receipt)), '_blank', 'noopener,noreferrer');
    }

    return (
        <form onSubmit={openChat} noValidate className="mt-3 flex flex-col gap-3 border-t border-ink/10 pt-5">
            <Field
                label="WhatsApp pembeli"
                name="buyer_phone"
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
                Kirim struk
            </button>
        </form>
    );
}
