import { Form, Link } from '@inertiajs/react';

import EmptyState from '@/components/EmptyState';
import Field from '@/components/Field';
import PageHeader from '@/components/PageHeader';
import AppLayout from '@/layouts/AppLayout';
import { buttonClass } from '@/lib/buttons';
import { formatRupiah } from '@/lib/products';
import { formatStoreClock } from '@/lib/shifts';
import type { Activity } from '@/types';

interface Person {
    id: number;
    name: string;
}

interface Props {
    date: string;
    /** The one person shown, or `null` for everyone. */
    user_id: number | null;
    people: Person[];
    /** The latest first. */
    activities: Activity[];
}

export default function ActivitiesIndex({ date, user_id, people, activities }: Props) {
    const person = people.find((someone) => someone.id === user_id);

    return (
        <AppLayout title="Aktivitas">
            <PageHeader
                title="Aktivitas"
                description="Siapa melakukan apa di toko, terbaru di atas. Penjualan biasa ada di Riwayat."
                actions={<ActivityFilter date={date} userId={user_id} people={people} />}
            />

            {activities.length === 0 ? (
                <EmptyState>
                    {person === undefined
                        ? 'Tidak ada aktivitas di tanggal ini.'
                        : `Tidak ada aktivitas ${person.name} di tanggal ini.`}
                </EmptyState>
            ) : (
                <ol className="divide-y divide-ink/10 rounded-xl bg-white/70 ring-1 ring-ink/10">
                    {activities.map((activity, index) => (
                        <ActivityRow key={index} activity={activity} />
                    ))}
                </ol>
            )}
        </AppLayout>
    );
}

function ActivityFilter({ date, userId, people }: { date: string; userId: number | null; people: Person[] }) {
    return (
        <Form key={`${date}-${userId}`} action="/activities" method="get" className="flex flex-wrap items-end gap-3">
            {({ processing }) => (
                <>
                    <Field label="Tanggal" name="date" type="date" defaultValue={date} required />
                    <label className="flex flex-col gap-1.5">
                        <span className="text-sm font-medium">Orang</span>
                        <select
                            name="user_id"
                            defaultValue={userId ?? ''}
                            className="rounded-md bg-ink/[0.06] px-4 py-3 outline-none focus:bg-ink/[0.09] focus:ring-2 focus:ring-pine/40"
                        >
                            <option value="">Semua</option>
                            {people.map((person) => (
                                <option key={person.id} value={person.id}>
                                    {person.name}
                                </option>
                            ))}
                        </select>
                    </label>
                    <button type="submit" disabled={processing} className={buttonClass('secondary', true)}>
                        {processing ? 'Memuat...' : 'Tampilkan'}
                    </button>
                </>
            )}
        </Form>
    );
}

function ActivityRow({ activity }: { activity: Activity }) {
    return (
        <li className="px-4 py-3.5 sm:px-5">
            <p className="text-sm text-ink/60">
                <time dateTime={activity.at} className="font-medium text-ink tabular-nums">
                    {formatStoreClock(activity.at)}
                </time>
                {' · '}
                {activity.user ?? 'Tidak tercatat'}
            </p>
            <div className="mt-0.5 flex flex-wrap items-baseline justify-between gap-x-6">
                <Link href={activity.href} className="min-w-0 font-medium break-words text-pine hover:underline">
                    {activity.title}
                </Link>
                {activity.amount !== null && (
                    <p className="ml-auto text-sm tabular-nums">{formatRupiah(activity.amount)}</p>
                )}
            </div>
            {activity.details.map((detail, index) => (
                <p key={index} className="text-sm break-words text-ink/70">
                    {detail}
                </p>
            ))}
        </li>
    );
}
