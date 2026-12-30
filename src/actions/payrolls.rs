use std::collections::HashSet;

use laravel::db;
use laravel::model::{create, update};
use laravel::time::civil::Date;
use laravel::validation::invalid;

use crate::models::{Advance, Payroll, STORE_TIMEZONE, Shift, ShiftKind, User};

const MINUTES_PER_HOUR: i64 = 60;

/// Finished shifts that no payment covers yet.
pub struct UnpaidWork {
    pub shifts: Vec<Shift>,
    /// Closing a shift and opening it again on the same day still counts as one.
    pub shift_count: u32,
    pub overtime_minutes: u32,
    /// Offline shifts that pemilik haven't checked yet, and overtime they haven't decided on. They're
    /// paid once pemilik do.
    pub waiting: Vec<Shift>,
}

/// What pemilik add to or take from the wages.
pub struct Adjustment {
    pub bonus: u32,
    pub deduction: u32,
    /// Taken off the karyawan's kasbon, up to what they still owe.
    pub advance_deduction: u32,
    pub note: Option<String>,
}

impl UnpaidWork {
    pub async fn until(karyawan: &User, last_day: Date) -> laravel::Result<UnpaidWork> {
        let end = last_day.tomorrow()?.in_tz(STORE_TIMEZONE)?.timestamp();
        let unpaid = Shift::query()
            .filter(Shift::user_id.eq(karyawan.id))
            .filter(Shift::payroll_id.is_null())
            .filter(Shift::pay_refused.eq(false))
            .filter(Shift::closed_at.is_not_null())
            .filter(Shift::opened_at.lt(end))
            .order_by(Shift::opened_at)
            .get()
            .await?;
        let mut waiting = Vec::new();
        let mut shifts = Vec::new();
        let mut overtime_minutes = 0;
        for shift in unpaid {
            if shift.needs_review || shift.overtime_waits(karyawan)? {
                waiting.push(shift);
                continue;
            }
            overtime_minutes += shift.approved_overtime_minutes()?;
            shifts.push(shift);
        }

        Ok(UnpaidWork {
            shift_count: count_unpaid(karyawan, &shifts).await?,
            overtime_minutes: u32::try_from(overtime_minutes)?,
            shifts,
            waiting,
        })
    }

    /// Wages before any bonus or deduction, without the fraction of a rupiah.
    pub fn wages(&self, karyawan: &User) -> i64 {
        let overtime = i64::from(self.overtime_minutes) * i64::from(karyawan.overtime_wage) / MINUTES_PER_HOUR;

        i64::from(self.shift_count) * i64::from(karyawan.shift_wage) + overtime
    }
}

/// Pays for the unpaid shifts up to `last_day`. `seen_total` is the amount pemilik agreed to, so a shift
/// that closed in the meantime can't change it unnoticed.
pub async fn pay(
    user: &User,
    karyawan: &User,
    last_day: Date,
    adjustment: Adjustment,
    seen_total: u32,
) -> laravel::Result<Payroll> {
    db::transaction(async |_| {
        // Holding the account keeps two payments from covering the same shifts.
        let karyawan = User::query().lock_for_update().find_or_fail(karyawan.id).await?;
        if karyawan.shift_wage == 0 {
            invalid!(total => "Isi dulu upah per shift di akun karyawan ini.");
        }

        let work = UnpaidWork::until(&karyawan, last_day).await?;
        let (Some(first), Some(last)) = (work.shifts.first(), work.shifts.last()) else {
            invalid!(total => "Tidak ada shift yang belum dibayar.");
        };
        let total = total_after(&adjustment, work.wages(&karyawan))?;
        if i64::from(adjustment.advance_deduction) > Advance::owed_by(karyawan.id).await? {
            invalid!(advance_deduction => "Lebih dari sisa kasbonnya.");
        }
        if total != seen_total {
            invalid!(total => "Hitungannya baru saja berubah. Periksa lagi sebelum membayar.");
        }

        let payroll = create!(Payroll {
            user_id: karyawan.id,
            first_day: first.opened_on()?,
            last_day: last.opened_on()?,
            shift_count: work.shift_count,
            shift_wage: karyawan.shift_wage,
            overtime_minutes: work.overtime_minutes,
            overtime_wage: karyawan.overtime_wage,
            bonus: adjustment.bonus,
            deduction: adjustment.deduction,
            advance_deduction: adjustment.advance_deduction,
            note: adjustment.note.clone(),
            total,
            paid_by: user.id,
        })
        .await?;
        let paid = Shift::query().filter(Shift::id.is_in(work.shifts.iter().map(|shift| shift.id)));
        update!(paid { payroll_id: payroll.id }).await?;

        Ok(payroll)
    })
    .await
}

/// Takes the payment back, so its shifts can be paid again.
pub async fn cancel(user: &User, payroll: &Payroll, reason: &str) -> laravel::Result<()> {
    db::transaction(async |_| {
        let mut payroll = Payroll::query().lock_for_update().find_or_fail(payroll.id).await?;
        if payroll.cancelled_at.is_some() {
            invalid!(reason => "Gaji ini sudah dibatalkan.");
        }

        let paid = Shift::query().filter(Shift::payroll_id.eq(payroll.id));
        update!(paid {
            payroll_id: None::<u64>
        })
        .await?;
        update!(payroll {
            cancelled_at: laravel::now(),
            cancelled_by: user.id,
            cancel_reason: reason,
        })
        .await?;

        Ok(())
    })
    .await
}

fn total_after(adjustment: &Adjustment, wages: i64) -> laravel::Result<u32> {
    let total = wages + i64::from(adjustment.bonus) - i64::from(adjustment.deduction);
    if total < 0 {
        invalid!(deduction => "Potongan lebih besar dari gajinya.");
    }
    let total = total - i64::from(adjustment.advance_deduction);
    if total < 0 {
        invalid!(advance_deduction => "Potongan kasbon lebih besar dari sisa gajinya.");
    }
    let Ok(total) = u32::try_from(total) else {
        invalid!(bonus => "Jumlahnya terlalu besar.");
    };

    Ok(total)
}

/// Leaves out a shift that was already paid earlier that day and then opened again.
async fn count_unpaid(karyawan: &User, shifts: &[Shift]) -> laravel::Result<u32> {
    let Some(first) = shifts.first() else {
        return Ok(0);
    };
    let first_day = first.opened_on()?.in_tz(STORE_TIMEZONE)?.timestamp();
    let paid = Shift::query()
        .filter(Shift::user_id.eq(karyawan.id))
        .filter(Shift::payroll_id.is_not_null())
        .filter(Shift::opened_at.ge(first_day))
        .get()
        .await?;

    Ok(u32::try_from(turns(shifts)?.difference(&turns(&paid)?).count())?)
}

fn turns(shifts: &[Shift]) -> laravel::Result<HashSet<(Date, ShiftKind)>> {
    shifts
        .iter()
        .map(|shift| Ok((shift.opened_on()?, shift.kind)))
        .collect()
}
