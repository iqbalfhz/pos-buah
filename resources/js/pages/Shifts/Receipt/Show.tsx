import { Printer } from 'lucide-react';

import PageHeader from '@/components/PageHeader';
import { ReceiptDesk, ReceiptPaper, ReceiptRow, ReceiptTotal } from '@/components/Receipt';
import AppLayout from '@/layouts/AppLayout';
import { buttonClass } from '@/lib/buttons';
import { formatRupiah } from '@/lib/products';
import { PAYMENT_LABELS } from '@/lib/sales';
import { cashCountLines, describeCashDifference, drawerLines, formatStoreTime, SHIFT_LABELS } from '@/lib/shifts';
import type { Settings, Shift, ShiftDrawer, ShiftSales } from '@/types';

const SECTION = 'mt-2 border-t border-dashed border-black/60 pt-1.5';

interface Props {
    /** The shared `shift` is the user's open one, maybe none. */
    shown_shift: Shift;
    cashier: string;
    sales: ShiftSales;
    drawer: ShiftDrawer;
    settings: Settings;
}

export default function ShiftReceiptShow({ shown_shift: shift, cashier, sales, drawer, settings }: Props) {
    const label = SHIFT_LABELS[shift.kind];

    return (
        <AppLayout title={`Struk ${label}`}>
            <PageHeader
                title="Struk tutup shift"
                description={`${label}, ${cashier}, dibuka ${formatStoreTime(shift.opened_at)}`}
                back={{ href: `/shifts/${shift.id}`, label }}
            />

            <div className="flex flex-wrap items-start gap-x-12 gap-y-8">
                <ReceiptDesk>
                    <ReceiptPaper
                        settings={settings}
                        heading={
                            <>
                                <p className="font-semibold">TUTUP SHIFT</p>
                                <p>
                                    {label} · {cashier}
                                </p>
                                <p>Buka {formatStoreTime(shift.opened_at)}</p>
                                {shift.closed_at && <p>Tutup {formatStoreTime(shift.closed_at)}</p>}
                            </>
                        }
                    >
                        <SalesLines sales={sales} />
                        <DrawerLines shift={shift} sales={sales} drawer={drawer} />
                        <Signatures />
                    </ReceiptPaper>
                </ReceiptDesk>

                <div className="flex w-full max-w-56 flex-col gap-3 print:hidden">
                    <button type="button" onClick={() => window.print()} className={buttonClass('secondary')}>
                        <Printer size={16} aria-hidden />
                        Cetak struk
                    </button>
                    <p className="text-sm text-ink/60">
                        Struk batal dan retur dihitung atas struk dari shift ini, juga yang dicatat setelah shift
                        ditutup.
                    </p>
                </div>
            </div>
        </AppLayout>
    );
}

/** What the shift's receipts took in. A pickup counts only what was left after its deposit. */
function SalesLines({ sales }: { sales: ShiftSales }) {
    return (
        <div className={SECTION}>
            <ReceiptRow label="Transaksi">{sales.transactions}</ReceiptRow>
            <ReceiptRow label={PAYMENT_LABELS.cash}>{formatRupiah(sales.cash)}</ReceiptRow>
            <ReceiptRow label={PAYMENT_LABELS.qris}>{formatRupiah(sales.qris)}</ReceiptRow>
            <ReceiptRow label={PAYMENT_LABELS.transfer}>{formatRupiah(sales.transfer)}</ReceiptRow>
            <ReceiptRow label={PAYMENT_LABELS.bon}>{formatRupiah(sales.bon)}</ReceiptRow>
            {sales.voids > 0 && (
                <ReceiptRow label={`Struk batal (${sales.voids})`}>{formatRupiah(sales.voided)}</ReceiptRow>
            )}
            {sales.returns > 0 && (
                <ReceiptRow label={`Retur (${sales.returns})`}>{formatRupiah(sales.refunded)}</ReceiptRow>
            )}
        </div>
    );
}

function DrawerLines({ shift, sales, drawer }: { shift: Shift; sales: ShiftSales; drawer: ShiftDrawer }) {
    return (
        <div className={SECTION}>
            {drawerLines(shift.opening_cash, sales, drawer).map((line) => (
                <ReceiptRow key={line.label} label={line.label}>
                    {formatRupiah(line.amount)}
                </ReceiptRow>
            ))}
            <ReceiptTotal label="Seharusnya di laci">{formatRupiah(drawer.expected_cash)}</ReceiptTotal>
            <ReceiptRow label="Dihitung">
                {shift.counted_cash === null ? 'Belum dihitung' : formatRupiah(shift.counted_cash)}
            </ReceiptRow>
            {shift.cash_count !== null &&
                cashCountLines(shift.cash_count).map((line) => (
                    <ReceiptRow key={line.label} label={line.label}>
                        {formatRupiah(line.amount)}
                    </ReceiptRow>
                ))}
            {shift.counted_cash !== null && (
                <ReceiptRow label="Selisih">{describeCashDifference(drawer.cash_difference)}</ReceiptRow>
            )}
        </div>
    );
}

/** Room for both to sign when the drawer changes hands. */
function Signatures() {
    return (
        <div className={`${SECTION} grid grid-cols-2 gap-[3mm] text-center`}>
            {['Kasir', 'Pemilik'].map((signer) => (
                <div key={signer}>
                    <div className="h-[12mm] border-b border-black/60" />
                    <p className="mt-0.5">{signer}</p>
                </div>
            ))}
        </div>
    );
}
