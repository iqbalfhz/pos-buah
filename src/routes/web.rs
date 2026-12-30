use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::Throttle;
use laravel::prelude::*;
use laravel::routing::{Action, resource};

use crate::http::handlers::users::advances;
use crate::http::handlers::{
    activities, cash_outs, customer_display, customers, dashboard, debt_payments, expenses, markdowns, offline_logins,
    offline_sales, offline_shifts, orders, packings, payment_checks, payrolls, price_labels, prices, products, profile,
    report_days, report_sales, report_workbook, reports, sales, sessions, settings, shifts, shopping_list,
    stock_counts, stock_entries, stock_losses, supplier_payments, suppliers, users,
};
use crate::http::middleware::{require_active_account, require_open_shift};

/// Each username has its own limit too. This one stops an address from trying many usernames.
const LOGINS_PER_MINUTE: u32 = 20;

pub fn routes(route: &mut Router) {
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        route
            .post("/login", sessions::store)
            .middleware(Throttle::per_minute(LOGINS_PER_MINUTE));
    });

    // Open to everyone, because the service worker keeps these pages for when the internet is down.
    resource!(offline_sales::{create});
    resource!(customer_display::{show}).single();

    route.middleware((Authenticate, require_active_account)).group(|route| {
        route.post("/logout", sessions::destroy);
        // Outside the shift check, so shifts and sales still arrive after the shift has ended.
        resource!(offline_shifts::{store});
        resource!(offline_sales::{store});

        route.middleware(require_open_shift).group(|route| {
            route.get("/", dashboard::show);

            resource!(shifts::{create, store, show, edit, update}).without_middleware_for::<require_open_shift>([
                Action::Create,
                Action::Store,
                Action::Show,
            ]);
            // Printed right after closing, when the cashier has no open shift anymore.
            resource!(shifts::receipt::{show})
                .single()
                .without_middleware_for::<require_open_shift>([Action::Show]);
            resource!(shifts::reviews::{store});
            resource!(shifts::overtime_approvals::{store});
            resource!(sales::{index, create, store, show});
            resource!(sales::voids::{create, store});
            resource!(sales::sale_returns::{create, store, show}).shallow();
            resource!(sales::reviews::{store});
            resource!(orders::{index, create, store, show});
            resource!(orders::pickups::{store});
            resource!(orders::cancellations::{store});
            resource!(offline_logins::{store});
            resource!(reports::{show}).single();
            resource!(report_days::{index});
            resource!(report_sales::{index});
            resource!(report_workbook::{show}).single();
            resource!(activities::{index});
            resource!(products);
            resource!(products::stock_movements::{index});
            resource!(products::prices::{index});
            resource!(customers::{index, create, store, show, edit, update});
            resource!(customers::invoice::{show}).single();
            resource!(debt_payments::{store, show});
            resource!(debt_payments::cancellations::{store});
            resource!(cash_outs::{create, store, show});
            resource!(cash_outs::cancellations::{store});
            resource!(prices).single();
            resource!(markdowns::{store, destroy});
            resource!(price_labels::{show}).single();
            resource!(users::{index, create, store, edit, update});
            resource!(users::advances::{index, store});
            resource!(advances::cancellations::{store});
            resource!(users::payrolls::{create, store});
            resource!(payrolls::{index, show});
            resource!(payrolls::cancellations::{store});
            resource!(expenses::{index, store});
            resource!(expenses::cancellations::{store});
            resource!(payment_checks::{index, store, destroy});
            resource!(settings).single();
            resource!(profile::{edit, update}).single();
            resource!(stock_entries);
            resource!(stock_entries::cancellations::{store});
            resource!(stock_entries::supplier_returns::{store});
            resource!(stock_entries::supplier_returns::cancellations::{store});
            resource!(stock_losses);
            resource!(stock_losses::cancellations::{store});
            resource!(packings);
            resource!(packings::cancellations::{store});
            resource!(stock_counts::{create, store});
            resource!(shopping_list::{show}).single();
            resource!(suppliers::{index, create, store, show, edit, update});
            resource!(supplier_payments::{store, show});
            resource!(supplier_payments::cancellations::{store});
        });
    });

    route.fallback(async || laravel::abort(404));
}
