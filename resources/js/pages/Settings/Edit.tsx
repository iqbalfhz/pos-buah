import { Form } from '@inertiajs/react';
import { type ReactNode, useState } from 'react';

import Field from '@/components/Field';
import RadioPills from '@/components/RadioPills';
import SubmitButton from '@/components/SubmitButton';
import TextArea from '@/components/TextArea';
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

            <Form action="/settings" method="put" className="mt-8 flex max-w-md flex-col gap-12">
                {({ errors, processing }) => (
                    <>
                        <Section
                            title="Toko"
                            description="Dicetak di bagian atas struk. Yang dikosongkan tidak ikut dicetak."
                        >
                            <Field
                                label="Nama usaha"
                                name="business_name"
                                defaultValue={settings.business_name}
                                maxLength={60}
                                error={errors.business_name}
                                required
                            />
                            <TextArea
                                label="Alamat (boleh kosong)"
                                name="address"
                                defaultValue={settings.address ?? ''}
                                rows={2}
                                maxLength={160}
                                error={errors.address}
                            />
                            <Field
                                label="Telepon atau WhatsApp (boleh kosong)"
                                name="phone"
                                defaultValue={settings.phone ?? ''}
                                maxLength={60}
                                error={errors.phone}
                            />
                            <Field
                                label="Media sosial (boleh kosong)"
                                name="social_media"
                                defaultValue={settings.social_media ?? ''}
                                placeholder="Contoh: IG @namatoko"
                                maxLength={100}
                                error={errors.social_media}
                            />
                        </Section>

                        <Section title="Struk">
                            <TextArea
                                label="Kalimat di bawah struk (boleh kosong)"
                                name="receipt_footer"
                                defaultValue={settings.receipt_footer ?? ''}
                                rows={3}
                                maxLength={255}
                                error={errors.receipt_footer}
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
                        </Section>

                        <Section
                            title="Pajak dan diskon"
                            description="Pajak ditambahkan di atas harga barang. Isi 0 kalau toko tidak memungut pajak, atau kalau karyawan tidak boleh memberi diskon. Diskon dari pemilik tidak dibatasi."
                        >
                            <PercentField
                                label="Pajak (%)"
                                name="tax_percent"
                                defaultValue={settings.tax_percent}
                                error={errors.tax_percent}
                            />
                            <PercentField
                                label="Diskon karyawan paling banyak (% dari belanjaan)"
                                name="max_discount_percent"
                                defaultValue={settings.max_discount_percent}
                                error={errors.max_discount_percent}
                            />
                        </Section>

                        <SubmitButton processing={processing}>Simpan pengaturan</SubmitButton>
                    </>
                )}
            </Form>
        </AppLayout>
    );
}

interface SectionProps {
    title: string;
    description?: string;
    children: ReactNode;
}

function Section({ title, description, children }: SectionProps) {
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

interface PercentFieldProps {
    label: string;
    name: string;
    defaultValue: number;
    error?: string;
}

function PercentField(props: PercentFieldProps) {
    return <Field type="number" inputMode="numeric" min={0} max={100} required {...props} />;
}
