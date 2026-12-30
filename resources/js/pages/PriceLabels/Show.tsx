import { Plus, Printer } from 'lucide-react';
import { useState } from 'react';

import Badge from '@/components/Badge';
import ButtonLink from '@/components/ButtonLink';
import DataTable from '@/components/DataTable';
import EmptyState from '@/components/EmptyState';
import PageHeader from '@/components/PageHeader';
import AppLayout from '@/layouts/AppLayout';
import { buttonClass } from '@/lib/buttons';
import { changedToday, markdownLine, wholesaleLine } from '@/lib/labels';
import { formatRupiah, PRICE_UNITS } from '@/lib/products';
import { formatStoreDay } from '@/lib/shifts';
import type { PaperWidth, PriceLabel } from '@/types';

// On a phone, the wholesale price sits under the fruit's name so the table fits.
const WIDE_ONLY = 'hidden sm:table-cell';

interface Props {
    /** Active products by name. */
    products: PriceLabel[];
    paper_width: PaperWidth;
}

export default function PriceLabelsShow({ products, paper_width }: Props) {
    const [picked, setPicked] = useState(() => changedToday(products));
    const toPrint = products.filter((product) => picked.has(product.id));

    function toggle(id: number) {
        setPicked((current) => {
            const next = new Set(current);
            if (next.has(id)) {
                next.delete(id);
            } else {
                next.add(id);
            }

            return next;
        });
    }

    function toggleAll() {
        setPicked(toPrint.length === products.length ? new Set() : new Set(products.map((product) => product.id)));
    }

    return (
        <AppLayout title="Label harga">
            <PageHeader
                title="Label harga"
                back={{ href: '/prices/edit', label: 'Harga' }}
                description="Harga yang sudah disimpan, dicetak selebar kertas struk. Produk yang harganya berubah hari ini sudah dicentang. Pilihan tidak disimpan."
                actions={
                    toPrint.length > 0 && (
                        <button type="button" onClick={() => window.print()} className={buttonClass()}>
                            <Printer size={16} aria-hidden />
                            Cetak {toPrint.length} label
                        </button>
                    )
                }
            />

            {products.length === 0 ? (
                <EmptyState
                    action={
                        <ButtonLink href="/products/create" icon={Plus}>
                            Tambah produk
                        </ButtonLink>
                    }
                >
                    Belum ada produk aktif.
                </EmptyState>
            ) : (
                <>
                    <div className="print:hidden">
                        <DataTable>
                            <thead>
                                <tr>
                                    <th className="w-0">
                                        <input
                                            type="checkbox"
                                            checked={toPrint.length === products.length}
                                            ref={(input) => {
                                                if (input) {
                                                    input.indeterminate =
                                                        toPrint.length > 0 && toPrint.length < products.length;
                                                }
                                            }}
                                            onChange={toggleAll}
                                            className="size-4 accent-pine"
                                            aria-label="Pilih semua produk"
                                        />
                                    </th>
                                    <th>Produk</th>
                                    <th className="text-right">Eceran</th>
                                    <th className={WIDE_ONLY}>Grosir</th>
                                </tr>
                            </thead>
                            <tbody>
                                {products.map((product) => (
                                    <LabelRow
                                        key={product.id}
                                        product={product}
                                        isPicked={picked.has(product.id)}
                                        onToggle={() => toggle(product.id)}
                                    />
                                ))}
                            </tbody>
                        </DataTable>
                        {toPrint.length === 0 && (
                            <p className="mt-5 text-sm text-ink/60">Centang minimal satu produk untuk mencetak.</p>
                        )}
                    </div>
                    <LabelSlip labels={toPrint} paperWidth={paper_width} />
                </>
            )}
        </AppLayout>
    );
}

interface LabelRowProps {
    product: PriceLabel;
    isPicked: boolean;
    onToggle: () => void;
}

function LabelRow({ product, isPicked, onToggle }: LabelRowProps) {
    const checkbox = `label-${product.id}`;
    const wholesale = wholesaleLine(product);
    const markdown = markdownLine(product);

    return (
        <tr className="align-top">
            <td>
                <input
                    id={checkbox}
                    type="checkbox"
                    checked={isPicked}
                    onChange={onToggle}
                    className="mt-0.5 size-4 accent-pine"
                />
            </td>
            <td className="whitespace-normal sm:whitespace-nowrap">
                <label htmlFor={checkbox} className="flex cursor-pointer flex-wrap items-center gap-x-2 gap-y-1">
                    <span className="font-medium">{product.name}</span>
                    {product.code !== null && (
                        <span className="text-sm text-ink/60 tabular-nums">Kode {product.code}</span>
                    )}
                    {product.changed_today && <Badge tone="good">Berubah hari ini</Badge>}
                </label>
                {wholesale && <span className="block text-xs text-ink/60 sm:hidden">{wholesale}</span>}
            </td>
            <td className="text-right">
                {formatRupiah(product.markdown_price ?? product.price)}/{PRICE_UNITS[product.sell_by]}
                {markdown && <span className="block text-xs text-brick">{markdown}</span>}
            </td>
            <td className={`${WIDE_ONLY} text-ink/70`}>{wholesale ?? '-'}</td>
        </tr>
    );
}

interface SlipProps {
    labels: PriceLabel[];
    paperWidth: PaperWidth;
}

/** One label after another, as wide as the receipt paper, with a dashed line to cut along. */
function LabelSlip({ labels, paperWidth }: SlipProps) {
    const printedOn = formatStoreDay(Date.now());

    return (
        <div style={{ width: `${paperWidth}mm` }} className="hidden text-black print:block">
            {labels.map((label) => {
                const wholesale = wholesaleLine(label);
                const markdown = markdownLine(label);

                return (
                    <article
                        key={label.id}
                        className="break-inside-avoid border-b border-dashed border-black/60 px-[3mm] py-[4mm]"
                    >
                        <p className="flex items-baseline justify-between gap-2">
                            <span className="min-w-0 font-serif text-lg leading-tight break-words">{label.name}</span>
                            {label.code !== null && (
                                <span className="text-sm font-bold tabular-nums">{label.code}</span>
                            )}
                        </p>
                        <p className="mt-1 leading-none">
                            <span className="text-3xl font-bold tabular-nums">
                                {formatRupiah(label.markdown_price ?? label.price)}
                            </span>
                            <span className="text-sm">/{PRICE_UNITS[label.sell_by]}</span>
                        </p>
                        {markdown && <p className="mt-1.5 text-[11px] leading-snug font-bold">{markdown}</p>}
                        {wholesale && <p className="mt-1.5 text-[11px] leading-snug">{wholesale}</p>}
                        <p className="mt-1.5 text-[9px]">Harga {printedOn}</p>
                    </article>
                );
            })}
        </div>
    );
}
