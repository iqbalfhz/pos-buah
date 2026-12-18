export type Role = 'pemilik' | 'karyawan';

export type User = {
    id: number;
    name: string;
    username: string;
    role: Role;
};

export type SharedProps = {
    name: string;
    status: string | null;
    user: User | null;
};

export type SellBy = 'berat' | 'paket';

export type Product = {
    id: number;
    name: string;
    sell_by: SellBy;
    price: number;
    wholesale_price: number | null;
    wholesale_min_gram: number | null;
    stock: number;
    avg_cost: number;
    is_active: boolean;
};

export type ProductOption = Pick<Product, 'id' | 'name' | 'sell_by'>;
