import { usePage } from '@inertiajs/react';
import { Printer } from 'lucide-react';
import { useState } from 'react';

import DataTable from '@/components/DataTable';
import EmptyState from '@/components/EmptyState';
import LinkPills from '@/components/LinkPills';
import PageHeader from '@/components/PageHeader';
import { ReceiptRow } from '@/components/Receipt';
import Section from '@/components/Section';
import TableNumberInput from '@/components/TableNumberInput';
import WhatsAppSend from '@/components/WhatsAppSend';
import AppLayout from '@/layouts/AppLayout';
import { buttonClass } from '@/lib/buttons';
import { formatKg, formatStock } from '@/lib/products';
import { formatStoreDay } from '@/lib/shifts';
import { type Amounts, formatKilograms, orderLines, SHOPPING_DAYS, suggestedAmounts } from '@/lib/shopping';
import { orderText } from '@/lib/whatsapp';
import type { PaperWidth, SharedProps, ShoppingGroup } from '@/types';

// On a phone, the stock and its pace sit under the fruit's name so the table fits.
const WIDE_ONLY = 'hidden sm:table-cell';
const WITHOUT_SUPPLIER = 'Tanpa pemasok';

interface Props {
    days: number;
    /** Suppliers by name, then fruit without one. */
    groups: ShoppingGroup[];
    paper_width: PaperWidth;
}

export default function ShoppingListShow({ days, groups, paper_width }: Props) {
    const store = usePage<SharedProps>().props.name;
    const [amounts, setAmounts] = useState(() => suggestedAmounts(groups));
    const setAmount = (id: number, typed: string) => setAmounts((current) => ({ ...current, [id]: typed }));

    return (
        <AppLayout title="Daftar belanja">
            <PageHeader
                title="Daftar belanja"
                description="Buah yang stoknya tidak cukup untuk hari yang dipilih, menurut pemakaian 7 hari terakhir. Sarannya dibulatkan ke atas ke kg utuh dan boleh diubah sebelum dikirim atau dicetak. Tidak ada yang disimpan."
                actions={
                    <>
                        <DayPicker days={days} />
                        {groups.length > 0 && (
                            <button type="button" onClick={() => window.print()} className={buttonClass('secondary')}>
                                <Printer size={16} aria-hidden />
                                Cetak
                            </button>
                        )}
                    </>
                }
            />

            {groups.length === 0 ? (
                <EmptyState>Semua buah cukup untuk {days} hari menurut pemakaian 7 hari terakhir.</EmptyState>
            ) : (
                <>
                    <div className="print:hidden">
                        {groups.map((group) => (
                            <SupplierOrder
                                key={group.supplier?.id ?? 0}
                                group={group}
                                store={store}
                                amounts={amounts}
                                onAmountChange={setAmount}
                            />
                        ))}
                        <p className="mt-10 text-sm text-ink/60">
                            Paket tidak ikut, karena dibuat lewat packing dan buahnya sudah ikut terhitung.
                        </p>
                    </div>
                    <ShoppingSlip
                        store={store}
                        days={days}
                        groups={groups}
                        amounts={amounts}
                        paperWidth={paper_width}
                    />
                </>
            )}
        </AppLayout>
    );
}

function DayPicker({ days }: { days: number }) {
    return (
        <div className="flex flex-col gap-2">
            <span className="text-sm font-medium">Cukup untuk berapa hari</span>
            <LinkPills
                label="Cukup untuk berapa hari"
                options={SHOPPING_DAYS.map((option) => ({
                    href: `/shopping-list?days=${option}`,
                    label: String(option),
                    isCurrent: option === days,
                }))}
            />
        </div>
    );
}

interface SupplierOrderProps {
    group: ShoppingGroup;
    store: string;
    amounts: Amounts;
    onAmountChange: (id: number, typed: string) => void;
}

function SupplierOrder({ group, store, amounts, onAmountChange }: SupplierOrderProps) {
    const { supplier, items } = group;
    const lines = orderLines(items, amounts);

    return (
        <Section
            title={supplier?.name ?? WITHOUT_SUPPLIER}
            description={
                supplier ? undefined : 'Buah yang belum pernah stok masuk, atau pemasok terakhirnya sudah nonaktif.'
            }
        >
            <DataTable>
                <thead>
                    <tr>
                        <th>Buah</th>
                        <th className={`${WIDE_ONLY} text-right`}>Stok</th>
                        <th className={`${WIDE_ONLY} text-right`}>Terpakai 7 hari</th>
                        <th>Beli</th>
                    </tr>
                </thead>
                <tbody>
                    {items.map((item) => (
                        <tr key={item.id} className="align-top">
                            <td className="whitespace-normal sm:whitespace-nowrap">
                                <span className="block pt-2 font-medium">{item.name}</span>
                                <span className="block text-xs text-ink/60 sm:hidden">
                                    Stok {formatStock(item.sell_by, item.stock)}, terpakai{' '}
                                    {formatKg(item.used_last_week)} seminggu
                                </span>
                            </td>
                            <td className={`${WIDE_ONLY} text-right`}>
                                <span className="block pt-2">{formatStock(item.sell_by, item.stock)}</span>
                            </td>
                            <td className={`${WIDE_ONLY} text-right`}>
                                <span className="block pt-2">{formatKg(item.used_last_week)}</span>
                            </td>
                            <td>
                                <TableNumberInput
                                    value={amounts[item.id] ?? ''}
                                    onChange={(event) => onAmountChange(item.id, event.target.value)}
                                    suffix="kg"
                                    min={0}
                                    step="any"
                                    inputMode="decimal"
                                    aria-label={`Beli ${item.name} (kg)`}
                                />
                            </td>
                        </tr>
                    ))}
                </tbody>
            </DataTable>

            {lines.length > 0 ? (
                <WhatsAppSend
                    label={supplier ? `WhatsApp ${supplier.name}` : 'WhatsApp penjual'}
                    name={`phone_${supplier?.id ?? 0}`}
                    defaultPhone={supplier?.phone ?? ''}
                    button={supplier ? `Kirim ke ${supplier.name}` : 'Kirim pesanan'}
                    message={orderText(store, supplier?.name ?? null, lines)}
                    className="mt-5 max-w-sm"
                />
            ) : (
                <p className="mt-5 text-sm text-ink/60">Isi jumlah minimal satu buah untuk mengirim pesanan.</p>
            )}
        </Section>
    );
}

interface SlipProps {
    store: string;
    days: number;
    groups: ShoppingGroup[];
    amounts: Amounts;
    paperWidth: PaperWidth;
}

/** Printed as wide as the receipt paper, with only the fruit that has an amount. */
function ShoppingSlip({ store, days, groups, amounts, paperWidth }: SlipProps) {
    return (
        <article
            style={{ width: `${paperWidth}mm` }}
            className="hidden px-[3mm] py-[4mm] text-[11px] leading-snug text-black print:block"
        >
            <header className="text-center break-words">
                <p className="font-serif text-base">{store}</p>
                <p>Daftar belanja untuk {days} hari</p>
                <p>{formatStoreDay(Date.now())}</p>
            </header>
            {groups.map((group) => {
                const lines = orderLines(group.items, amounts);
                if (lines.length === 0) {
                    return null;
                }

                return (
                    <section
                        key={group.supplier?.id ?? 0}
                        className="mt-2 border-t border-dashed border-black/60 pt-1.5"
                    >
                        <p className="font-semibold break-words">{group.supplier?.name ?? WITHOUT_SUPPLIER}</p>
                        {lines.map((line) => (
                            <ReceiptRow key={line.id} label={line.name}>
                                {formatKilograms(line.kilograms)}
                            </ReceiptRow>
                        ))}
                    </section>
                );
            })}
        </article>
    );
}
