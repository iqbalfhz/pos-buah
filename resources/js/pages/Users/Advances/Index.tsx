import { Form, Link } from '@inertiajs/react';

import Badge from '@/components/Badge';
import DrawerSource from '@/components/DrawerSource';
import EmptyState from '@/components/EmptyState';
import Field from '@/components/Field';
import { Figure, FigureRow } from '@/components/Figures';
import PageHeader from '@/components/PageHeader';
import Panel from '@/components/Panel';
import Section from '@/components/Section';
import SubmitButton from '@/components/SubmitButton';
import AppLayout from '@/layouts/AppLayout';
import { formatRupiah } from '@/lib/products';
import { formatDays } from '@/lib/reports';
import { formatStoreTime } from '@/lib/shifts';
import type { Advance, Drawer, Payroll, User } from '@/types';

// The most one kasbon may be, as the server checks it.
const MAX_AMOUNT = 100_000_000;

type Deduction = Pick<Payroll, 'id' | 'first_day' | 'last_day' | 'advance_deduction' | 'created_at'>;

interface Props {
    account: User;
    owed: number;
    /** The latest first, cancelled ones too. */
    advances: Advance[];
    /** Payments that took kasbon back, the latest first. */
    deductions: Deduction[];
    /** `null` while no shift is running. */
    drawer: Drawer | null;
}

export default function UsersAdvancesIndex({ account, owed, advances, deductions, drawer }: Props) {
    const deducted = deductions.reduce((sum, deduction) => sum + deduction.advance_deduction, 0);

    return (
        <AppLayout title={`Kasbon ${account.name}`}>
            <PageHeader
                title={`Kasbon ${account.name}`}
                description="Uang yang diambil lebih dulu dari gaji. Sisanya dipotong saat gajinya dibayar, dan bisa dicicil."
                back={{ href: '/payrolls', label: 'Gaji' }}
            />

            <FigureRow label="Kasbon" className="mb-10">
                <Figure label="Sisa kasbon" value={formatRupiah(owed)} isHero />
                <Figure label="Sudah dipotong dari gaji" value={formatRupiah(deducted)} />
            </FigureRow>

            <AdvanceForm account={account} drawer={drawer} />

            <Section
                title="Riwayat kasbon"
                description="Kasbon bisa dibatalkan selama belum ikut dipotong dari gaji. Kasbon dari laci hanya selama shift lacinya masih buka."
            >
                {advances.length === 0 ? (
                    <EmptyState>{account.name} belum pernah kasbon.</EmptyState>
                ) : (
                    <ul className="divide-y divide-ink/10 border-y border-ink/10">
                        {advances.map((advance) => (
                            <AdvanceItem key={advance.id} advance={advance} />
                        ))}
                    </ul>
                )}
            </Section>

            {deductions.length > 0 && (
                <Section title="Dipotong dari gaji">
                    <ul className="divide-y divide-ink/10 border-y border-ink/10">
                        {deductions.map((deduction) => (
                            <DeductionItem key={deduction.id} deduction={deduction} />
                        ))}
                    </ul>
                </Section>
            )}
        </AppLayout>
    );
}

function AdvanceForm({ account, drawer }: { account: User; drawer: Drawer | null }) {
    return (
        <Panel title="Catat kasbon" className="max-w-md">
            <Form
                action={`/users/${account.id}/advances`}
                method="post"
                resetOnSuccess
                className="mt-5 flex flex-col gap-5"
            >
                {({ errors, processing }) => (
                    <>
                        <Field
                            label="Jumlah (Rp)"
                            name="amount"
                            type="number"
                            inputMode="numeric"
                            min={1}
                            max={MAX_AMOUNT}
                            error={errors.amount}
                            required
                        />
                        <Field label="Catatan, kalau ada" name="note" maxLength={255} error={errors.note} />
                        <DrawerSource drawer={drawer} error={errors.from_drawer} />
                        <SubmitButton processing={processing}>Catat kasbon</SubmitButton>
                    </>
                )}
            </Form>
        </Panel>
    );
}

function AdvanceItem({ advance }: { advance: Advance }) {
    const isStanding = advance.cancelled_at === null;

    return (
        <li className={`py-4 text-sm ${isStanding ? '' : 'text-ink/45'}`}>
            <div className="flex flex-wrap items-baseline justify-between gap-x-4 gap-y-1">
                <span className="font-medium">{formatStoreTime(advance.created_at)}</span>
                <span className={`tabular-nums ${isStanding ? '' : 'line-through'}`}>
                    {formatRupiah(advance.amount)}
                </span>
            </div>
            <p className={`mt-1 flex flex-wrap items-center gap-2 ${isStanding ? 'text-ink/60' : ''}`}>
                {advance.from_drawer ? 'Dari laci' : 'Di luar laci'}, dicatat {advance.recorded_by}
                {!isStanding && <Badge tone="danger">Dibatalkan</Badge>}
            </p>
            {advance.note && <p className="mt-1">{advance.note}</p>}
            {!isStanding && <p className="mt-1">Alasan batal: {advance.cancel_reason}</p>}
            {advance.can_cancel && <CancelForm advance={advance} />}
        </li>
    );
}

function CancelForm({ advance }: { advance: Advance }) {
    const effect = advance.from_drawer
        ? `Uangnya kembali dihitung ada di laci, dan sisa kasbon turun ${formatRupiah(advance.amount)}.`
        : `Sisa kasbon turun ${formatRupiah(advance.amount)}.`;

    return (
        <details className="mt-3">
            <summary className="cursor-pointer font-medium text-brick hover:underline">Batalkan kasbon</summary>
            <p className="mt-3 text-ink/70">{effect} Pembatalan tidak bisa diurungkan.</p>
            <Form action={`/advances/${advance.id}/cancellations`} method="post" className="mt-4 flex flex-col gap-5">
                {({ errors, processing }) => (
                    <>
                        <Field label="Alasan" name="reason" maxLength={255} error={errors.reason} required />
                        <SubmitButton processing={processing} busyLabel="Membatalkan..." variant="danger">
                            Batalkan kasbon
                        </SubmitButton>
                    </>
                )}
            </Form>
        </details>
    );
}

function DeductionItem({ deduction }: { deduction: Deduction }) {
    return (
        <li className="flex flex-wrap items-baseline justify-between gap-x-4 gap-y-1 py-4 text-sm">
            <span>
                <Link href={`/payrolls/${deduction.id}`} className="font-medium text-pine hover:underline">
                    Gaji shift {formatDays(deduction.first_day, deduction.last_day)}
                </Link>
                <span className="block text-ink/60">Dibayar {formatStoreTime(deduction.created_at)}</span>
            </span>
            <span className="tabular-nums">{formatRupiah(deduction.advance_deduction)}</span>
        </li>
    );
}
