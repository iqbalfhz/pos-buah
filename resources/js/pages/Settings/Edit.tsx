import { Form } from '@inertiajs/react';
import { useState } from 'react';

import Field from '@/components/Field';
import RadioPills from '@/components/RadioPills';
import SubmitButton from '@/components/SubmitButton';
import AppLayout from '@/layouts/AppLayout';
import type { PaperWidth, Settings } from '@/types';

const PAPER_OPTIONS: { value: PaperWidth; label: string }[] = [
    { value: '58', label: '58 mm' },
    { value: '80', label: '80 mm' },
];

export default function SettingsEdit({ settings }: { settings: Settings }) {
    const [paperWidth, setPaperWidth] = useState(settings.receipt_paper_width);

    return (
        <AppLayout title="Pengaturan">
            <h1 className="font-serif text-4xl">Pengaturan</h1>

            <Form action="/settings" method="put" className="mt-8 flex max-w-md flex-col gap-5">
                {({ errors, processing }) => (
                    <>
                        <Field
                            label="Nama usaha"
                            name="business_name"
                            defaultValue={settings.business_name}
                            maxLength={60}
                            error={errors.business_name}
                            required
                        />
                        <RadioPills
                            legend="Lebar kertas struk"
                            name="receipt_paper_width"
                            options={PAPER_OPTIONS}
                            value={paperWidth}
                            onChange={setPaperWidth}
                            hint="Samakan dengan kertas di printer kasir."
                            error={errors.receipt_paper_width}
                        />

                        <SubmitButton processing={processing}>Simpan pengaturan</SubmitButton>
                    </>
                )}
            </Form>
        </AppLayout>
    );
}
