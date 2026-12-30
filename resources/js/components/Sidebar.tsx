import { Link, usePage } from '@inertiajs/react';
import {
    BookUser,
    CalendarClock,
    ChartColumn,
    Citrus,
    ClipboardList,
    HandCoins,
    House,
    Landmark,
    ListChecks,
    LogOut,
    type LucideIcon,
    Package,
    PackagePlus,
    PackageX,
    ReceiptText,
    Scale,
    ScrollText,
    Settings,
    ShoppingBasket,
    Tags,
    Truck,
    Users,
    Wallet,
    X,
} from 'lucide-react';

import { initials } from '@/lib/dashboard';
import { ROLE_LABELS } from '@/lib/users';
import type { SharedProps, User } from '@/types';

const CASHIER_SCREEN = '/sales/create';
const PROFILE = '/profile/edit';

interface MenuItem {
    label: string;
    href: string;
    icon: LucideIcon;
    isCurrent: (url: string) => boolean;
    isOwnerOnly?: boolean;
}

const startsWith = (prefix: string) => (url: string) => url.startsWith(prefix);

const MENU: { label: string; items: MenuItem[] }[] = [
    {
        label: 'Jualan',
        items: [
            { label: 'Beranda', href: '/', icon: House, isCurrent: (url) => url === '/' },
            {
                label: 'Riwayat',
                href: '/sales',
                icon: ReceiptText,
                isCurrent: (url) => url.startsWith('/sales') && !url.startsWith(CASHIER_SCREEN),
            },
            { label: 'Pesanan', href: '/orders', icon: CalendarClock, isCurrent: startsWith('/orders') },
            { label: 'Laporan', href: '/reports', icon: ChartColumn, isCurrent: startsWith('/reports') },
            {
                label: 'Pelanggan',
                href: '/customers',
                icon: BookUser,
                isCurrent: (url) => url.startsWith('/customers') || url.startsWith('/debt-payments'),
            },
            { label: 'Kas keluar', href: '/cash-outs/create', icon: HandCoins, isCurrent: startsWith('/cash-outs') },
        ],
    },
    {
        label: 'Stok',
        items: [
            {
                label: 'Stok masuk',
                href: '/stock-entries/create',
                icon: PackagePlus,
                isCurrent: startsWith('/stock-entries'),
            },
            {
                label: 'Buah terbuang',
                href: '/stock-losses/create',
                icon: PackageX,
                isCurrent: startsWith('/stock-losses'),
            },
            {
                label: 'Packing',
                href: '/packings/create',
                icon: Package,
                isCurrent: startsWith('/packings'),
                isOwnerOnly: true,
            },
            {
                label: 'Stok opname',
                href: '/stock-counts/create',
                icon: Scale,
                isCurrent: startsWith('/stock-counts'),
                isOwnerOnly: true,
            },
            {
                label: 'Daftar belanja',
                href: '/shopping-list',
                icon: ClipboardList,
                isCurrent: startsWith('/shopping-list'),
                isOwnerOnly: true,
            },
            {
                label: 'Pemasok',
                href: '/suppliers',
                icon: Truck,
                isCurrent: (url) => url.startsWith('/suppliers') || url.startsWith('/supplier-payments'),
                isOwnerOnly: true,
            },
        ],
    },
    {
        label: 'Toko',
        items: [
            { label: 'Produk', href: '/products', icon: Citrus, isCurrent: startsWith('/products'), isOwnerOnly: true },
            { label: 'Harga', href: '/prices/edit', icon: Tags, isCurrent: startsWith('/prices'), isOwnerOnly: true },
            {
                label: 'Karyawan',
                href: '/users',
                icon: Users,
                isCurrent: (url) => url.startsWith('/users') && !url.includes('/payrolls'),
                isOwnerOnly: true,
            },
            {
                label: 'Gaji',
                href: '/payrolls',
                icon: Wallet,
                isCurrent: (url) => url.includes('/payrolls'),
                isOwnerOnly: true,
            },
            {
                label: 'Biaya',
                href: '/expenses',
                icon: Landmark,
                isCurrent: startsWith('/expenses'),
                isOwnerOnly: true,
            },
            {
                label: 'Cek pembayaran',
                href: '/payment-checks',
                icon: ListChecks,
                isCurrent: startsWith('/payment-checks'),
                isOwnerOnly: true,
            },
            {
                label: 'Aktivitas',
                href: '/activities',
                icon: ScrollText,
                isCurrent: startsWith('/activities'),
                isOwnerOnly: true,
            },
            {
                label: 'Pengaturan',
                href: '/settings/edit',
                icon: Settings,
                isCurrent: startsWith('/settings'),
                isOwnerOnly: true,
            },
        ],
    },
];

interface Props {
    user: User;
    /** Only matters below the `lg` breakpoint, where the sidebar slides in over the page. */
    isOpen: boolean;
    onClose: () => void;
}

export default function Sidebar({ user, isOpen, onClose }: Props) {
    const { props, url } = usePage<SharedProps>();
    const isPemilik = user.role === 'pemilik';
    const slide = isOpen ? 'translate-x-0' : 'invisible -translate-x-full lg:visible lg:translate-x-0';

    return (
        <>
            {isOpen && <div className="fixed inset-0 z-30 bg-ink/40 lg:hidden" onClick={onClose} aria-hidden />}

            <aside
                className={`fixed inset-y-0 left-0 z-40 flex w-64 flex-col bg-pine-deep text-paper transition-transform duration-200 print:hidden ${slide}`}
            >
                <div className="flex items-start justify-between gap-2 px-5 pt-6 pb-5">
                    <Link href="/" className="font-serif text-2xl leading-tight">
                        {props.name}
                    </Link>
                    <button
                        type="button"
                        onClick={onClose}
                        aria-label="Tutup menu"
                        className="-mr-2 rounded-full p-2 text-paper/70 hover:bg-paper/10 hover:text-paper lg:hidden"
                    >
                        <X size={20} />
                    </button>
                </div>

                <div className="px-4">
                    <Link
                        href={CASHIER_SCREEN}
                        aria-current={url.startsWith(CASHIER_SCREEN) ? 'page' : undefined}
                        className="flex items-center justify-center gap-2 rounded-full bg-paper px-4 py-2.5 text-sm font-semibold text-pine-deep transition-colors hover:bg-mint"
                    >
                        <ShoppingBasket size={18} strokeWidth={2} />
                        Buka kasir
                    </Link>
                </div>

                <nav aria-label="Menu utama" className="mt-6 flex-1 overflow-y-auto px-3 pb-6">
                    {MENU.map((group) => {
                        const items = group.items.filter((item) => isPemilik || !item.isOwnerOnly);

                        return (
                            items.length > 0 && (
                                <div key={group.label} className="mt-5 first:mt-0">
                                    <p className="px-3 pb-1.5 text-[11px] font-semibold tracking-[0.14em] text-paper/40 uppercase">
                                        {group.label}
                                    </p>
                                    <ul className="flex flex-col gap-0.5">
                                        {items.map((item) => (
                                            <li key={item.href}>
                                                <MenuLink item={item} isCurrent={item.isCurrent(url)} />
                                            </li>
                                        ))}
                                    </ul>
                                </div>
                            )
                        );
                    })}
                </nav>

                <div className="flex items-center gap-1 border-t border-paper/10 px-3 py-3">
                    <Link
                        href={PROFILE}
                        aria-current={url.startsWith(PROFILE) ? 'page' : undefined}
                        title="Profil"
                        className="flex min-w-0 flex-1 items-center gap-3 rounded-lg px-2 py-2 transition-colors hover:bg-paper/[0.06] aria-[current=page]:bg-paper/[0.12]"
                    >
                        <span className="grid size-9 shrink-0 place-items-center rounded-full bg-paper/15 text-sm font-semibold">
                            {initials(user.name)}
                        </span>
                        <span className="min-w-0">
                            <span className="block truncate text-sm font-medium">{user.name}</span>
                            <span className="block text-xs text-paper/60">{ROLE_LABELS[user.role]} · Profil</span>
                        </span>
                    </Link>
                    <Link
                        href="/logout"
                        method="post"
                        as="button"
                        aria-label="Keluar"
                        title="Keluar"
                        className="rounded-full p-2 text-paper/70 transition-colors hover:bg-paper/10 hover:text-paper"
                    >
                        <LogOut size={18} />
                    </Link>
                </div>
            </aside>
        </>
    );
}

function MenuLink({ item, isCurrent }: { item: MenuItem; isCurrent: boolean }) {
    const Icon = item.icon;
    const colors = isCurrent
        ? 'bg-paper/[0.12] font-medium text-paper'
        : 'text-paper/70 hover:bg-paper/[0.06] hover:text-paper';

    return (
        <Link
            href={item.href}
            aria-current={isCurrent ? 'page' : undefined}
            className={`flex items-center gap-3 rounded-lg px-3 py-2 text-sm transition-colors ${colors}`}
        >
            <Icon size={18} strokeWidth={1.75} className={isCurrent ? 'text-mint' : undefined} />
            {item.label}
        </Link>
    );
}
