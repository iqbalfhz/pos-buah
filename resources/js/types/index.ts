export type Role = 'pemilik' | 'karyawan';

export type User = {
    id: number;
    name: string;
    username: string;
    role: Role;
    is_active: boolean;
};

export type Account = User & {
    has_pin: boolean;
};

export type ShiftKind = 'reguler' | 'shift_1' | 'shift_2';

export type Shift = {
    id: number;
    user_id: number;
    kind: ShiftKind;
    opening_cash: number;
    opened_at: string;
    closed_at: string | null;
    counted_cash: number | null;
};

export type CurrentShift = Pick<Shift, 'id' | 'kind'> & {
    ends_at: string | null;
};

export type SharedProps = {
    name: string;
    status: string | null;
    user: User | null;
    shift: CurrentShift | null;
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

export type CashierProduct = Pick<
    Product,
    'id' | 'name' | 'sell_by' | 'price' | 'wholesale_price' | 'wholesale_min_gram'
>;

export type PaymentMethod = 'cash' | 'qris' | 'transfer';

export type Sale = {
    id: number;
    number: string;
    total: number;
    payment_method: PaymentMethod;
    paid_amount: number;
    change_amount: number;
    /** What the server's own prices made of an offline sale's total. */
    recalculated_total: number | null;
    voided_at: string | null;
    created_at: string;
};

/** Who voided a sale and why. */
export type Voiding = {
    by: string;
    reason: string;
};

export type SaleItem = {
    id: number;
    product_name: string;
    sell_by: SellBy;
    price: number;
    quantity: number;
    subtotal: number;
};

/** The store day's last receipt, like { day: "2026-12-21", sequence: 3 }. */
export type LastReceipt = {
    day: string;
    sequence: number;
};

/** What a receipt prints of a sale. */
export type ReceiptSale = Pick<
    Sale,
    'number' | 'total' | 'payment_method' | 'paid_amount' | 'change_amount' | 'created_at'
>;

/** A sale made without a connection, waiting in this browser to be sent. */
export type OfflineSale = ReceiptSale & {
    uuid: string;
    shift_pass: string;
    sequence: number;
    cashier: string;
    items: (SaleItem & { product_id: number })[];
    /** Why the server refused it, or `null` while it waits. */
    rejection: string | null;
};

export type Period = 'hari' | 'minggu' | 'bulan';

export type Earnings = {
    transactions: number;
    sales: number;
    cost: number;
    discarded: number;
    profit: number;
};

export type StockNote = {
    id: number;
    kind: 'masuk' | 'terbuang' | 'packing';
    quantity: number;
    cost: number;
    supplier_name: string | null;
    note: string | null;
    created_at: string;
    product_name: string;
    sell_by: SellBy;
    user_name: string;
};

export type ShiftSummary = Shift & {
    cashier: string;
    is_uncounted: boolean;
    cash_difference: number | null;
    overtime_minutes: number | null;
};

/** In mm. */
export type PaperWidth = '58' | '80';

export type Settings = {
    business_name: string;
    receipt_paper_width: PaperWidth;
};
