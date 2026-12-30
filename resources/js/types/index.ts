export type Role = 'pemilik' | 'karyawan';

export type User = {
    id: number;
    name: string;
    username: string;
    role: Role;
    is_active: boolean;
    /** When the PIN was last set, or `null` without a PIN. */
    pin_set_at: string | null;
};

export type Account = User & {
    has_pin: boolean;
};

export type ShiftKind = 'reguler' | 'shift_1' | 'shift_2';

/** Pieces of each note and coin, by its value in rupiah. */
export type CashCount = Record<number, number>;

export type Shift = {
    id: number;
    uuid: string;
    user_id: number;
    kind: ShiftKind;
    opening_cash: number;
    opened_at: string;
    closed_at: string | null;
    counted_cash: number | null;
    /** How many of each note and coin `counted_cash` was. `null` for a drawer counted as one sum. */
    cash_count: CashCount | null;
    is_offline: boolean;
    /** The payment that covered it, or `null` while unpaid. */
    payroll_id: number | null;
    /** A karyawan's offline shift that pemilik check before it's paid. */
    needs_review: boolean;
    /** Pemilik judged it made up, so it's never paid. */
    pay_refused: boolean;
    /** Pemilik's answer to the overtime, `null` until they give one. Only approved overtime is paid. */
    overtime_approved: boolean | null;
};

export type CurrentShift = Pick<Shift, 'id' | 'uuid' | 'kind' | 'opening_cash' | 'opened_at'> & {
    ends_at: string | null;
};

/** The shift this PC last saw open. One opened here without internet has no id yet. */
export type KnownShift = Omit<CurrentShift, 'id'> & {
    user_id: number;
};

/** A shift opened or closed without a connection, waiting in this browser to be sent. */
export type OfflineShift = Pick<
    Shift,
    'uuid' | 'kind' | 'opening_cash' | 'opened_at' | 'closed_at' | 'counted_cash'
> & {
    offline_pass: string;
    /** Missing from shifts closed before the drawer was counted note by note. */
    cash_count?: CashCount;
    /** Why the server refused it, or `null` while it waits. */
    rejection: string | null;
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
    /** Typed at the cashier to add the product. */
    code: number | null;
    sell_by: SellBy;
    price: number;
    wholesale_price: number | null;
    wholesale_min_gram: number | null;
    stock: number;
    avg_cost: number;
    is_active: boolean;
    /** Store days the fruit stays fresh. `null` means no reminder. */
    shelf_life_days: number | null;
};

export type ProductOption = Pick<Product, 'id' | 'name' | 'sell_by'>;

/** Prices pemilik gave a product, next to the ones it had before. */
export type PriceChange = Pick<Product, 'price' | 'wholesale_price' | 'wholesale_min_gram' | 'avg_cost'> & {
    id: number;
    /** Empty when the product was just added with this price. */
    previous_price: number | null;
    previous_wholesale_price: number | null;
    previous_wholesale_min_gram: number | null;
    created_at: string;
    by: string;
};

/** A product, how long its stock lasts at the pace of the last 7 full store days, and how old it is. */
export type ProductStock = Product & {
    /** Grams or paket sold, and used for packing, during those days. */
    used_last_week: number;
    /** Whole days. `null` without use, below zero, or when no longer sold. */
    days_left: number | null;
    /** Lasts fewer days than Pengaturan allow. */
    is_running_out: boolean;
    /** How old its oldest stock is. `null` without stock, or when no longer sold. */
    stock_age: StockAge | null;
    /** Kept as many days as it stays fresh, or more. */
    is_aging: boolean;
};

/** A product kept as many days as it stays fresh, which Perlu dicek lists. */
export type AgingProduct = ProductStock & { stock_age: StockAge; shelf_life_days: number };

/** How old a product's oldest stock is, taking the stock left as the latest to arrive. */
export interface StockAge {
    /** Store days since the oldest stock still left arrived. */
    days: number;
    /** Grams or paket left of it. */
    quantity: number;
    /** More is left than every arrival of the last 30 days brought, so that part is older than `days`. */
    is_older: boolean;
}

/** Fruit running short for the days pemilik shop for. */
export type ShoppingItem = Product & {
    /** Grams sold, and used for packing, during the last 7 full store days. */
    used_last_week: number;
    /** Whole kg the stock lacks to last those days at that pace. */
    kilograms: number;
};

/** Fruit to buy from one supplier. */
export type ShoppingGroup = {
    /** `null` for fruit whose latest stock in came from no supplier still active. */
    supplier: Supplier | null;
    items: ShoppingItem[];
};

/** A product, and what its last stock in cost per kg or paket, ongkos angkut included. `null` before any stock came in. */
export type PricedProduct = Product & {
    last_purchase: { unit_cost: number; includes_transport: boolean; bought_at: string } | null;
    /** Each supplier's latest price of the last 30 store days, cheapest first. */
    supplier_prices: SupplierPrice[];
};

export type SupplierPrice = {
    supplier_name: string;
    unit_cost: number;
    bought_at: string;
};

/** A product's saved prices, and whether they changed today so its label needs printing again. */
export type PriceLabel = Product & {
    changed_today: boolean;
    /** Today's obral, which the label shows in place of the usual price. */
    markdown_price: number | null;
};

/** A regular pemilik let pay later (bon). */
export type Customer = {
    id: number;
    name: string;
    phone: string | null;
    note: string | null;
    /** The most this customer may owe. `null` means no limit, and zero means no bon at all. */
    debt_limit: number | null;
    is_active: boolean;
};

export type CustomerWithDebt = Customer & {
    debt: number;
    /** Store days since their oldest unpaid bon, or `null` while they owe nothing. */
    debt_days: number | null;
    /** Unpaid for more days than Pengaturan allow. */
    is_overdue: boolean;
};

export type CustomerSort = 'nama' | 'utang_terlama';

/** A customer the cashier may pick for a bon, without their phone or note. */
export type BonCustomer = Pick<Customer, 'id' | 'name' | 'debt_limit'> & { debt: number };

/** A bon sale not paid off yet. Payments pay off the oldest bon first. */
export type UnpaidBon = {
    id: number;
    number: string;
    created_at: string;
    total: number;
    remaining: number;
};

/** An unpaid bon as the faktur prints it: what was bought, and what returns and payments took off it. */
export type InvoiceBon = UnpaidBon & {
    items: SaleItem[];
    returned: number;
    paid: number;
};

/** What a bon receipt prints about the customer: what they owe once this sale is added. */
export type BonReceipt = {
    customer: string;
    debt: number;
};

export type CashierProduct = Pick<
    Product,
    'id' | 'name' | 'code' | 'sell_by' | 'price' | 'wholesale_price' | 'wholesale_min_gram'
> & {
    /** Today's obral, where this screen sells at it. */
    markdown_price: number | null;
};

export type PaymentMethod = 'cash' | 'qris' | 'transfer' | 'bon';

export type Sale = {
    id: number;
    number: string;
    tax_percent: number;
    /** Part of the total. */
    tax: number;
    total: number;
    payment_method: PaymentMethod;
    paid_amount: number;
    change_amount: number;
    /** Paid in cash when the rest went by QRIS or transfer (bayar campuran). Zero otherwise. */
    cash_part: number;
    /** Who owes a bon sale. */
    customer_id: number | null;
    /** What that customer owed once this sale was added, as the receipt prints it. */
    customer_debt: number | null;
    /** What the server's own prices made of an offline sale's total. */
    recalculated_total: number | null;
    /** The order this sale picked up. */
    order_id: number | null;
    /** Part of the total the order paid before, as its deposit. */
    deposit: number;
    /** The delivered order's ongkir, part of the total but no fruit sold. */
    shipping_fee: number;
    voided_at: string | null;
    created_at: string;
};

export type DepositOutcome = 'dikembalikan' | 'hangus';

export type OrderStatus = 'menunggu' | 'diambil' | 'dibatalkan';

/** Fruit or paket ordered ahead, often with a deposit (DP). It's sold when picked up. */
export type Order = {
    id: number;
    customer_name: string;
    /** Shown to pemilik and to the cashier who took the order. */
    phone: string | null;
    /** Like "2026-12-24", a store day, to pick it up or deliver it. */
    pickup_on: string;
    note: string | null;
    /** Brought by the store's courier instead of picked up. */
    is_delivery: boolean;
    /** Shown, like the phone, to pemilik and to the cashier who took the order. */
    delivery_address: string | null;
    /** Like "sekitar 10.00". */
    delivery_time: string | null;
    tax_percent: number;
    /** Part of the total. */
    tax: number;
    /** Priced when ordered, and kept until picked up. The ongkir is part of it. */
    total: number;
    /** Never taxed. 0 when picked up. */
    shipping_fee: number;
    deposit: number;
    /** `null` without a deposit. */
    deposit_method: Exclude<PaymentMethod, 'bon'> | null;
    cancelled_at: string | null;
    /** What became of a cancelled order's deposit. `null` without one. */
    deposit_outcome: DepositOutcome | null;
    /** The shift whose drawer paid a refunded deposit back. `null` when paid outside the drawer. */
    refund_shift_id: number | null;
    created_at: string;
};

/** Keeps the product's name and price as they were when ordered. */
export type OrderItem = SaleItem & { product_id: number };

/** An order in the list, with when it was picked up. */
export type ListedOrder = Order & { picked_up_at: string | null };

/** Something someone did, on the activity page. Ordinary sales aren't listed. */
export type PaymentKind = 'sale' | 'deposit' | 'debt_payment';

/** QRIS or transfer money that should reach the store's account. */
export type BankPayment = {
    kind: PaymentKind;
    /** Of the sale, order, or bon payment. */
    id: number;
    paid_at: string;
    method: 'qris' | 'transfer';
    amount: number;
    description: string;
    href: string;
    /** `null` until pemilik find the money in the account. */
    check: { id: number; checked_by: string; checked_at: string } | null;
    /** Taken before pemilik began ticking payments off, so nobody is asked about it. */
    is_before_checks: boolean;
};

/** A store day with QRIS or transfers nobody found in the account yet. */
export type UncheckedDay = {
    date: string;
    count: number;
    amount: number;
};

export type Activity = {
    at: string;
    /** `null` for wages paid before the payer was noted. */
    user: string | null;
    title: string;
    /** Like a reason, or "Pajak: 10% → 11%". */
    details: string[];
    /** The money or stock value it moved, without a sign. */
    amount: number | null;
    /** The page it came from. */
    href: string;
};

/** A sale in the history, with the name of who owes it when it is a bon. */
export type ListedSale = Sale & { customer: string | null };

/** Fruit a customer brought back from a sale, and the money that went back with it. */
export type SaleReturn = {
    id: number;
    sale_id: number;
    /** Who recorded it. */
    user_id: number;
    /** The shift whose drawer paid cash back. `null` when it came from outside the drawer, or wasn't cash. */
    shift_id: number | null;
    /** Paid back the way the sale was paid. For a bon, it came off what the customer owes. */
    refund: number;
    /** Part of the refund. */
    tax: number;
    reason: string;
    created_at: string;
};

/** Part of a sale's line that came back, named by its sale item. */
export type ReturnedItem = {
    product_name: string;
    sell_by: SellBy;
    quantity: number;
    /** What the line's subtotal dropped by. */
    subtotal: number;
    /** Thrown away rather than put back in stock. */
    discarded: boolean;
};

/** A return as receipts show it. */
export type ReturnReceipt = SaleReturn & { items: ReturnedItem[] };

/** A line of a sale, and how much of it is still on the receipt after its returns. */
export type ReturnableItem = SaleItem & { left: number };

/** Who voided a sale and why. */
export type Voiding = {
    by: string;
    reason: string;
};

/** Money in by method, with the bon sold apart. `bon_paid` is bon paid off, already in its method. */
export type Payments = Record<PaymentMethod, number> & {
    /** Bon paid off, already counted in its method. */
    bon_paid: number;
    /** Order deposits paid, already counted in their method. */
    deposits: number;
    /** What orders picked up had paid before as deposits, so it isn't money in again. */
    deposits_used: number;
    /** Paid back for returns in cash, QRIS, or transfer, already taken off their method. */
    refunds: number;
};

/** Money a customer paid off their bon. */
export type DebtPayment = {
    id: number;
    customer_id: number;
    /** Who took the money. */
    user_id: number;
    /** `null` when pemilik took QRIS or transfer without a shift. */
    shift_id: number | null;
    amount: number;
    payment_method: Exclude<PaymentMethod, 'bon'>;
    /** What the customer still owed after paying, as the receipt prints it. */
    customer_debt: number;
    cancelled_at: string | null;
    created_at: string;
};

/** Who cancelled a record, like a cash out, a supplier payment, or an order, and why. */
export type Cancelling = {
    by: string;
    reason: string | null;
};

/** The running shift's drawer, whoever runs it. */
export type Drawer = {
    cashier: string;
    expected_cash: number;
};

/** Where the store buys its fruit and pakets, sometimes on credit (tempo). */
export type Supplier = {
    id: number;
    name: string;
    phone: string | null;
    note: string | null;
    is_active: boolean;
};

export type SupplierOption = Pick<Supplier, 'id' | 'name'>;

export type SupplierWithDebt = Supplier & {
    debt: number;
    /** Store days since their oldest unpaid stock entry, or `null` while the store owes them nothing. */
    debt_days: number | null;
};

/** `tempo` makes the stock's cost a debt to its supplier. */
export type StockPayment = 'lunas' | 'tempo';

/** Stock bought on credit and not paid off yet. Payments pay off the oldest first. */
export type UnpaidStockIn = {
    id: number;
    product_name: string;
    sell_by: SellBy;
    quantity: number;
    cost: number;
    remaining: number;
    created_at: string;
};

/** Money pemilik paid a supplier off stock bought on credit. */
export type SupplierPayment = {
    id: number;
    supplier_id: number;
    /** The shift whose drawer the cash came from, or `null` when paid outside the drawer. */
    shift_id: number | null;
    amount: number;
    cancelled_at: string | null;
    created_at: string;
};

/** `biaya_toko` lowers profit. `diambil_pemilik` only leaves the drawer. */
export type CashOutKind = 'biaya_toko' | 'diambil_pemilik';

/** Money taken out of the drawer during a shift, and who took it. */
export type CashOutEntry = {
    id: number;
    shift_id: number;
    kind: CashOutKind;
    amount: number;
    /** What the money was for. */
    note: string;
    cancelled_at: string | null;
    cancel_reason: string | null;
    created_at: string;
    user_name: string;
};

export type SaleItem = {
    id: number;
    product_name: string;
    sell_by: SellBy;
    price: number;
    quantity: number;
    /** Taken off the whole line, in rupiah. */
    discount: number;
    /** The line's share of the potongan per struk. Order lines leave it out, since orders have none. */
    cart_discount?: number;
    /** What's left after both. */
    subtotal: number;
    /** Sold at an obral price rather than the usual one. Order lines leave it out, since orders never are. */
    is_markdown?: boolean;
};

/** The store day's last receipt, like { day: "2026-12-21", sequence: 3 }. */
export type LastReceipt = {
    day: string;
    sequence: number;
};

/** What a receipt prints of a sale. */
export type ReceiptSale = Pick<
    Sale,
    'number' | 'tax_percent' | 'tax' | 'total' | 'payment_method' | 'paid_amount' | 'change_amount' | 'created_at'
> & {
    /** Part of the total an order paid before. Offline sales never pick an order up. */
    deposit?: number;
    /** A delivered order's ongkir, part of the total. Offline sales never deliver one. */
    shipping_fee?: number;
    /** Like `Sale`. Offline sales leave it out unless they were split. */
    cash_part?: number;
};

/** A sale made without a connection, waiting in this browser to be sent. */
export type OfflineSale = ReceiptSale & {
    uuid: string;
    /** Proves to the server who the cashier was. */
    offline_pass: string;
    shift_uuid: string;
    sequence: number;
    cashier: string;
    /** The potongan per struk. Sales kept before it have none. */
    cart_discount?: number;
    items: (SaleItem & { product_id: number })[];
    /** Why the server refused it, or `null` while it waits. */
    rejection: string | null;
};

/** What the cashier screen needs besides the cashier. */
export type CashierScreen = {
    products: CashierProduct[];
    settings: Settings;
    last_receipt: LastReceipt;
};

/** Whoever is selling, and in which shift. */
export type OnDutyCashier = {
    name: string;
    role: Role;
    offline_pass: string;
    shift: Pick<CurrentShift, 'uuid' | 'ends_at'>;
};

/** An account that may log in with a PIN on a PC that knows it. */
export type OfflineAccount = Pick<User, 'id' | 'pin_set_at'>;

/** A text only the right PIN can unlock. */
export type PinLocked = {
    salt: Uint8Array<ArrayBuffer>;
    iv: Uint8Array<ArrayBuffer>;
    bytes: ArrayBuffer;
};

/** Lets one account log in on this PC without internet. */
export type OfflineLogin = {
    user_id: number;
    name: string;
    role: Role;
    pin_set_at: string | null;
    locked_pass: PinLocked;
};

/** A login opened with the right PIN. */
export type OpenLogin = Pick<OfflineLogin, 'user_id' | 'name' | 'role'> & {
    offline_pass: string;
};

export type Period = 'hari' | 'minggu' | 'bulan' | 'tahun';

export type Earnings = {
    transactions: number;
    /** Already less the returns. */
    sales: number;
    /** Paid back for fruit customers returned. */
    returns: number;
    tax: number;
    cost: number;
    discarded: number;
    /** Minus when stock counts found less fruit than recorded, plus when they found more. */
    stock_difference: number;
    /** Plastic bags, ice, parking, and the like, paid from the drawer. */
    store_costs: number;
    /** Deposits the store kept from cancelled orders. */
    forfeited_deposits: number;
    /** Ongkir of delivered orders: no fruit sold, but profit. */
    shipping_fees: number;
    profit: number;
};

export type DayEarnings = Earnings & {
    date: string;
};

export type HourSales = {
    /** 8 is 08.00 to 08.59, store time. */
    hour: number;
    transactions: number;
    sales: number;
};

/** When in the store's day the sales of a report came. */
export type HourlySales = {
    /** From the first hour that sold to the last, the quiet hours between them included. */
    hours: HourSales[];
    /** Days that sold anything. */
    open_days: number;
};

/**
 * Wages and costs outside the drawer paid during the report's days, each counted on the day it was
 * paid, and the profit left after them. Profit leaves both out.
 */
export type NetProfit = {
    wages: number;
    expenses: number;
    net: number;
};

/** One person's sales during a report's days. Voids and returns count against whoever made the sale. */
export type CashierSales = {
    user_id: number;
    name: string;
    transactions: number;
    /** Already less the returns. */
    sales: number;
    voids: number;
    voided: number;
    returns: number;
    refunded: number;
    cash_short: number;
    cash_over: number;
    uncounted_shifts: number;
};

/** What was bought from one supplier during a report's days, and what of it is still owed today. */
export type SupplierPurchases = {
    /** `null` for stock entries typed before suppliers were kept. */
    supplier_id: number | null;
    supplier_name: string | null;
    entries: number;
    bought: number;
    /** Given back on these days, whenever it was bought. */
    returned: number;
    net: number;
    unpaid: number;
};

/** What one shift's receipts took in, and what of them was voided or returned since. */
export type ShiftSales = {
    transactions: number;
    /** Less the deposits orders paid before they were picked up. */
    cash: number;
    qris: number;
    transfer: number;
    bon: number;
    voids: number;
    voided: number;
    returns: number;
    refunded: number;
};

/** Where a shift's drawer money came from and went, besides its opening cash and cash sales. */
export type ShiftDrawer = {
    /** Bon paid off in cash. */
    debt_payments: number;
    /** Order deposits paid in cash. */
    deposits: number;
    /** Cash suppliers paid back for fruit returned to them. */
    refunded_by_suppliers: number;
    /** Cash out of the drawer that wasn't cancelled. */
    cash_taken_out: number;
    /** Cash paid to suppliers out of the drawer that wasn't cancelled. */
    paid_to_suppliers: number;
    /** Deposits of cancelled orders paid back from the drawer. */
    refunded_deposits: number;
    refunded_returns: number;
    /** Kasbon given out of the drawer that wasn't cancelled. */
    advances: number;
    expected_cash: number;
    cash_difference: number | null;
};

/** What one product added to profit during a report's days. Quantities are grams or paket. */
export type ProductEarnings = {
    product_id: number;
    product_name: string;
    sell_by: SellBy;
    sold: number;
    /** Of `sold`, what went at obral. */
    markdown_sold: number;
    /** After discounts, without tax. */
    sales: number;
    cost: number;
    discarded_quantity: number;
    discarded: number;
    /** Minus when stock counts found less fruit than recorded, plus when they found more. */
    stock_difference: number;
    /** Sales minus cost, fruit thrown away, and what stock counts found missing. */
    profit: number;
};

/** A product by how much it sold, counting the money after discounts. */
export type BestSeller = {
    product_id: number;
    product_name: string;
    sell_by: SellBy;
    quantity: number;
    sales: number;
};

export type MovementKind =
    | 'masuk'
    | 'terjual'
    | 'terbuang'
    | 'batal'
    | 'packing'
    | 'opname'
    | 'batal_masuk'
    | 'batal_terbuang'
    | 'batal_packing'
    | 'retur'
    | 'retur_pemasok'
    | 'batal_retur_pemasok';

/** Stock that came in, and who recorded it. */
export type StockEntry = {
    id: number;
    quantity: number;
    cost: number;
    /** Ongkos angkut, on top of `cost`. 0 when there was none. */
    transport_cost: number;
    supplier_name: string | null;
    /** Bought on credit (tempo). */
    on_credit: boolean;
    cancelled_at: string | null;
    created_at: string;
    product_name: string;
    sell_by: SellBy;
    user_name: string;
};

/** Grams or paket of a stock entry given back to its supplier, and the price they were bought for. */
export type Returned = {
    quantity: number;
    cost: number;
};

/** Fruit of a stock entry given back to its supplier, and who recorded it. */
export type SupplierReturn = {
    id: number;
    stock_entry_id: number;
    /** Minus, as stored: the stock it took away. */
    quantity: number;
    /** Minus, as stored: the price it took off the debt, or the money that came back. */
    cost: number;
    /** From stock bought on credit, so it came off the debt. */
    on_credit: boolean;
    /** The shift whose drawer took the money back, if any. */
    shift_id: number | null;
    /** Why it went back. */
    note: string;
    cancelled_at: string | null;
    cancel_reason: string | null;
    created_at: string;
    product_name: string;
    sell_by: SellBy;
    user_name: string;
};

/** Fruit thrown away, and who recorded it. */
export type StockLoss = {
    id: number;
    /** Minus, as stored: the stock it took away. */
    quantity: number;
    /** Minus, as stored: the value it took away. */
    cost: number;
    /** Busuk, rusak, or susut. */
    reason: string;
    cancelled_at: string | null;
    created_at: string;
    product_name: string;
    sell_by: SellBy;
    user_name: string;
};

/** One fruit a packing took. */
export type PackedFruit = {
    /** Minus, as stored: the grams it took. */
    quantity: number;
    /** Minus, as stored: the cost it moved into the pakets. */
    cost: number;
    product_name: string;
    sell_by: SellBy;
};

/** Fruit moved into pakets, and who packed it. */
export type Packing = {
    id: number;
    /** The pakets it made. */
    quantity: number;
    /** The fruit's cost the pakets took on. */
    cost: number;
    cancelled_at: string | null;
    created_at: string;
    /** The paket's name. */
    product_name: string;
    user_name: string;
    /** Empty for packings older than cancelling them. */
    fruits: PackedFruit[];
};

export type StockNote = {
    id: number;
    kind: Exclude<MovementKind, 'terjual' | 'batal'>;
    quantity: number;
    cost: number;
    supplier_name: string | null;
    note: string | null;
    created_at: string;
    product_name: string;
    sell_by: SellBy;
    user_name: string;
};

/** A change to the stock. Sales, or voids, that follow each other on one store day add up into one line. */
export type StockLine = {
    kind: MovementKind;
    quantity: number;
    /** The stock right after this line. */
    balance: number;
    first_at: string;
    last_at: string;
    /** How many sales or voids added up, null for other changes. */
    transactions: number | null;
    supplier_name: string | null;
    /** Null when the changes in the line have different notes. */
    note: string | null;
    /** Null when different people recorded the changes in the line. */
    user_name: string | null;
    /** The stock entry a `masuk` line shows, or a `retur_pemasok` line came from, null for other lines. */
    stock_entry_id: number | null;
};

export type StockCard = {
    opening: number;
    lines: StockLine[];
    closing: number;
};

export type ShiftSummary = Shift & {
    cashier: string;
    is_uncounted: boolean;
    cash_difference: number | null;
    overtime_minutes: number | null;
    /** A karyawan's overtime nobody answered yet, which holds the shift back from payment. */
    overtime_waits: boolean;
};

export type Payroll = {
    id: number;
    karyawan: string;
    first_day: string;
    last_day: string;
    shift_count: number;
    shift_wage: number;
    overtime_minutes: number;
    /** For each hour. */
    overtime_wage: number;
    bonus: number;
    deduction: number;
    /** Off the kasbon. `total` is what was left to pay after it. */
    advance_deduction: number;
    note: string | null;
    total: number;
    created_at: string;
    /** Its shifts are unpaid again. */
    cancelled_at: string | null;
};

/** Rent, electricity, or fuel pemilik paid outside the drawer. */
export type Expense = {
    id: number;
    /** The store day it was paid, like "2026-12-27". */
    paid_on: string;
    amount: number;
    note: string;
    cancelled_at: string | null;
    cancel_reason: string | null;
};

/** An obral running today, as the Harga page lists it. */
export type RunningMarkdown = {
    id: number;
    product_name: string;
    sell_by: SellBy;
    price: number;
    usual_price: number;
    avg_cost: number;
    /** The pemilik who started it. */
    created_by: string;
    created_at: string;
};

/** Money pemilik gave a karyawan ahead of their wages, taken back off them. */
export type Advance = {
    id: number;
    amount: number;
    note: string | null;
    from_drawer: boolean;
    /** The pemilik who gave it. */
    recorded_by: string;
    created_at: string;
    cancelled_at: string | null;
    cancel_reason: string | null;
    /** While its drawer is still open and no wages took it back. */
    can_cancel: boolean;
};

/** What a karyawan still owes on kasbon, zero too. */
export type OwedAdvances = {
    id: number;
    name: string;
    owed: number;
};

/** What a karyawan has earned since the last payment. */
export type UnpaidKaryawan = Pick<Payroll, 'shift_count' | 'shift_wage' | 'overtime_minutes' | 'overtime_wage'> & {
    id: number;
    name: string;
    wages: number;
    /** Shifts paid once pemilik check them or answer their overtime. */
    waiting_shifts: number;
};

/** In mm. */
export type PaperWidth = '58' | '80';

export type Settings = {
    business_name: string;
    address: string | null;
    phone: string | null;
    social_media: string | null;
    receipt_footer: string | null;
    receipt_paper_width: PaperWidth;
    /** Added on top of the prices. Zero while the store doesn't collect tax. */
    tax_percent: number;
    /** The most karyawan may take off a whole sale. Pemilik have no limit. */
    max_discount_percent: number;
    /** Bon unpaid for more days than this goes to Perlu dicek. `null` turns the reminder off. */
    debt_reminder_days: number | null;
    /** Stock that lasts fewer days than this goes to Perlu dicek. `null` turns the reminder off. */
    stock_reminder_days: number | null;
};
