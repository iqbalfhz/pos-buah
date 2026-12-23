import { Form } from '@inertiajs/react';
import { useState } from 'react';

import Field from '@/components/Field';
import FormSection from '@/components/FormSection';
import PageHeader from '@/components/PageHeader';
import RadioPills from '@/components/RadioPills';
import SubmitButton from '@/components/SubmitButton';
import TextArea from '@/components/TextArea';
import AppLayout from '@/layouts/AppLayout';
import type { PaperWidth, Settings } from '@/types';

const PAPER_OPTIONS: { value: PaperWidth; label: string }[] = [
    { value: '58', label: '58 mm' },
    { value: '80', label: '80 mm' },
];

/** The server allows up to a year. */
const MAX_REMINDER_DAYS = 365;
/** Fruit doesn't keep longer, so the server allows up to a month. */
const MAX_STOCK_REMINDER_DAYS = 30;

export default function SettingsEdit({ settings }: { settings: Settings }) {
    const [paperWidth, setPaperWidth] = useState(settings.receipt_paper_width);

    return (
        <AppLayout title="Pengaturan">
            <PageHeader
                title="Pengaturan"
                description="Data toko, struk, pajak, batas diskon karyawan, dan pengingat bon serta stok."
            />

            <Form action="/settings" method="put" className="flex max-w-md flex-col gap-12">
                {({ errors, processing }) => (
                    <>
                        <FormSection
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
                        </FormSection>

                        <FormSection title="Struk">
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
                        </FormSection>

                        <FormSection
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
                        </FormSection>

                        <FormSection
                            title="Bon pelanggan"
                            description="Pelanggan yang bonnya belum lunas lebih lama dari ini masuk daftar Perlu dicek di Beranda dan Laporan."
                        >
                            <Field
                                type="number"
                                inputMode="numeric"
                                label="Ingatkan bon yang belum lunas lebih dari (hari)"
                                name="debt_reminder_days"
                                defaultValue={settings.debt_reminder_days ?? ''}
                                min={0}
                                max={MAX_REMINDER_DAYS}
                                hint="Kosongkan kalau tidak perlu diingatkan."
                                error={errors.debt_reminder_days}
                            />
                        </FormSection>

                        <FormSection
                            title="Stok hampir habis"
                            description="Perkiraan memakai rata-rata yang terjual dan dipakai packing selama 7 hari terakhir. Produk yang stoknya cukup untuk kurang dari ini masuk daftar Perlu dicek di Beranda dan Laporan."
                        >
                            <Field
                                type="number"
                                inputMode="numeric"
                                label="Ingatkan stok yang cukup untuk kurang dari (hari)"
                                name="stock_reminder_days"
                                defaultValue={settings.stock_reminder_days ?? ''}
                                min={1}
                                max={MAX_STOCK_REMINDER_DAYS}
                                hint="Kosongkan kalau tidak perlu diingatkan."
                                error={errors.stock_reminder_days}
                            />
                        </FormSection>

                        <SubmitButton processing={processing}>Simpan pengaturan</SubmitButton>
                    </>
                )}
            </Form>
        </AppLayout>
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
