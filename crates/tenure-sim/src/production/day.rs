//! A day's work at the establishments.
//!
//! Each establishment does its work by itself, in the order of their identifiers, by the
//! [`Plan`] of the day.

use tenure_core::fixed::Quantity;
use tenure_core::table::Handle;

use super::plan::{Hire, KindOfDay, Plan, Recipe};
use super::wages::{Call, Work};
use super::{Batches, WHOLE_BATCH};
use crate::accounts::{Account, Accounts, Amount, Category, Good, Holder, Owner};
use crate::debts::Party;
use crate::establishments::{Establishment, EstablishmentId};
use crate::groups::Group;
use crate::jobs::Jobs;
use crate::population::{HouseholdId, PersonId, Position};
use crate::step::{Rows, Run};

/// The millionths of a batch, by which work is multiplied so that none of it is rounded.
const WHOLE: i128 = WHOLE_BATCH as i128;

/// Has every establishment that somebody runs call its hands for `day` and work its recipes, by the
/// `plan` of that day.
///
/// `wanted` says how much of a good an establishment is to have in its store at the end of the day
/// for others than itself. A sum that does not fit in 128 bits is taken as the largest that does.
///
/// An establishment whose wages are in arrears calls nobody. Gives everybody who was called.
pub(super) fn make_goods(
    run: &mut Run,
    day: u32,
    plan: &Plan<'_>,
    wanted: impl Fn(Handle<Establishment>, Good) -> Quantity,
    rows: &mut Rows,
) -> Vec<Call> {
    let goods = run.ruleset.mechanisms.goods.goods.len();
    let establishments = run.establishments.establishments();
    let columns = establishments.table().columns();
    let owners = run.accounts.holders().index().iter();
    let accounts = owners.filter_map(|(&owner, account)| match owner {
        Owner::Establishment(id) => Some((id, account)),
        Owner::Household(_) | Owner::Fund(_) | Owner::RuralUnit(_) => None,
    });
    let accounts: Vec<_> = accounts.collect();
    let mut accounts = accounts.into_iter().peekable();
    let before = std::mem::take(&mut run.batches.batches);
    let mut before = before.into_iter().peekable();
    let mut calls = Vec::new();
    let mut shop = Shop::new(goods);
    for (&id, establishment) in establishments.index().iter() {
        rows.add(1);
        shop.in_hand.batches.clear();
        while let Some(batch) = before.next_if(|batch| batch.establishment <= id) {
            shop.in_hand.batches.push(batch);
        }
        while accounts.next_if(|&(owner, _)| owner < id).is_some() {}
        let account = accounts.next_if(|&(owner, _)| owner == id);
        let slot = establishment.slot();
        let kind = &plan.kinds[usize::from(columns.kind[slot])];
        if let Some((_, account)) = account
            && columns.operator[slot].is_some()
            && !kind.recipes.is_empty()
        {
            let group = run.jobs.group(establishment);
            let debtor = Party::Holder(Owner::Establishment(id));
            let may_call = !run.debts.has_wages_in_arrears(debtor, day);
            shop.gather(plan, kind, &run.jobs, group, may_call);
            let stocked = shop.look_in_store(&run.accounts, account);
            rows.add(group.len() + stocked + shop.in_hand.batches.len());
            if let Some(pace) = shop.settle(kind, id, |good| wanted(establishment, good)) {
                shop.call(pace);
                for hand in shop.at_work.iter().filter(|hand| hand.rank == CALLED) {
                    run.jobs.set_called(group, hand.position, day + 1);
                    rows.add(1);
                }
                shop.work(kind, id, account, pace, &mut run.accounts, rows);
                calls.extend(shop.calls(kind, id));
            }
        }
        run.batches.batches.append(&mut shop.in_hand.batches);
    }
    calls
}

/// An establishment on a day. One is used for all of them in turn, so that its lists keep their
/// room.
struct Shop {
    /// The batches that it has in hand.
    in_hand: Batches,
    /// Its people, by their occupation and then in the order in which they work.
    hands: Vec<Hand>,
    /// Those of them who work that day, in the same order.
    at_work: Vec<Hand>,
    /// Its goods, by their positions.
    goods: Vec<Stock>,
    /// The work planned by each recipe of its kind.
    orders: Vec<Order>,
    /// The work planned for each occupation of its kind.
    tasks: Vec<Task>,
}

/// The rank of a [`Hand`] who is hired by the day or the piece.
const CALLED: u8 = 2;

/// Somebody who works at the establishment. They are in the order of the fields.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Hand {
    /// Their occupation, as a position among those of the kind.
    occupation: usize,
    /// 0 for one who is not hired, 1 for one hired for a term, and [`CALLED`] for one hired by the
    /// day or the piece, who has to be called.
    rank: u8,
    /// When one who has to be called last was.
    called: u32,
    person: PersonId,
    /// The position of their job among those of the establishment.
    position: usize,
    /// The minutes that they can work that day.
    minutes: u16,
    /// What a batch or a day of theirs costs.
    pay: Pay,
    /// The term on which they are hired.
    term: Option<Position>,
    /// The household that is paid for their work.
    household: HouseholdId,
}

/// What calling a hand costs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Pay {
    Day(i64),
    Piece(i64),
}

/// A good at the establishment.
#[derive(Clone, Copy, Debug, Default)]
struct Stock {
    /// What is in its store.
    stock: i64,
    /// What will be there once the recipes that have been gone through are worked.
    left: i128,
    /// What its own recipes will use.
    used: i128,
    /// The number of its recipes that can make the good that day.
    makers: i128,
}

/// The work planned by a recipe.
#[derive(Clone, Copy, Debug, Default)]
struct Order {
    /// Whether an occupation that it takes has nobody who can work that day.
    lacks_hands: bool,
    /// Whether it can be worked: the people and the inputs are there, or the inputs will be.
    is_open: bool,
    /// The millionths done of the batch in hand.
    done: u32,
    /// The batches to finish, with the one in hand.
    batches: i128,
    /// Those that were finished that day.
    finished: i128,
}

impl Order {
    /// The batches to begin.
    fn new_batches(&self) -> i128 {
        self.batches - i128::from(self.batches > 0 && self.done > 0)
    }

    /// The work to do, in millionths of a batch.
    fn work(&self) -> i128 {
        let whole = self.batches.saturating_mul(WHOLE);
        if self.batches > 0 {
            whole - i128::from(self.done)
        } else {
            0
        }
    }

    /// Leaves no more batches to begin than `most`, or as many as there are if it is `None`.
    fn limit(&mut self, most: Option<i128>) {
        if self.batches > 0 {
            let new = self.new_batches();
            let new = most.map_or(new, |most| most.min(new));
            self.batches = new + i128::from(self.done > 0);
        }
    }

    /// What is done of it at a pace, if no more batches than `most` can be begun.
    fn progress(&self, pace: Pace, most: Option<i128>) -> Progress {
        let work = pace.of(self.work());
        if work == 0 {
            return Progress::default();
        }
        let held = i128::from(self.done > 0);
        let done = work + i128::from(self.done);
        let (finished, rest) = (done / WHOLE, done % WHOLE);
        let begun = finished + i128::from(rest > 0) - held;
        match most {
            Some(most) if most < begun => Progress {
                begun: most,
                finished: most + held,
                rest: 0,
            },
            _ => Progress {
                begun,
                finished,
                rest,
            },
        }
    }
}

/// What is done of a recipe in a day.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Progress {
    /// The batches that are begun, whose inputs are taken.
    begun: i128,
    /// The batches that are finished, whose outputs are made.
    finished: i128,
    /// The millionths done of the batch that is left in hand.
    rest: i128,
}

impl Progress {
    /// Takes the inputs of a recipe from what is left of the goods, and adds its outputs.
    fn apply(&self, recipe: &Recipe, goods: &mut [Stock]) {
        for &(good, quantity) in &recipe.inputs {
            goods[usize::from(good.0)].left -= self.begun * i128::from(quantity);
        }
        for &(good, quantity) in &recipe.outputs {
            let left = &mut goods[usize::from(good.0)].left;
            *left = left.saturating_add(self.finished.saturating_mul(quantity.into()));
        }
    }
}

/// The work planned for an occupation.
#[derive(Clone, Copy, Debug, Default)]
struct Task {
    /// Whether somebody at the establishment has the occupation.
    has_hands: bool,
    /// The time that it takes, in millionths of a minute.
    time: i128,
    /// The work on the batches, in millionths of a batch.
    work: i128,
    /// What that work adds to the worth of the goods, in millionths of a base unit. Where a recipe
    /// takes several occupations, each has the part that it has of the minutes.
    gain: i128,
}

/// The part of the planned work that there is time for, as a fraction. It is 1 at most.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Pace {
    time: i128,
    needed: i128,
}

impl Pace {
    const FULL: Self = Self { time: 1, needed: 1 };

    /// The less of the two.
    fn min(self, other: Self) -> Self {
        let [own, others] =
            [(self, other), (other, self)].map(|(pace, by)| pace.time.saturating_mul(by.needed));
        if others < own { other } else { self }
    }

    /// This part of some work, rounded up.
    fn of(self, work: i128) -> i128 {
        if self.time >= self.needed {
            return work;
        }
        div_up(work.saturating_mul(self.time), self.needed)
    }
}

/// `dividend / divisor`, rounded up. Neither is negative.
fn div_up(dividend: i128, divisor: i128) -> i128 {
    dividend / divisor + i128::from(dividend % divisor > 0)
}

impl Shop {
    fn new(goods: usize) -> Self {
        Self {
            in_hand: Batches::default(),
            hands: Vec::new(),
            at_work: Vec::new(),
            goods: vec![Stock::default(); goods],
            orders: Vec::new(),
            tasks: Vec::new(),
        }
    }

    /// Finds the people who can work at an establishment of this kind, whose jobs are in `group`.
    /// Those who would have to be called are left out unless it `may_call` them.
    fn gather(
        &mut self,
        plan: &Plan<'_>,
        kind: &KindOfDay<'_>,
        jobs: &Jobs,
        group: Group,
        may_call: bool,
    ) {
        self.tasks.clear();
        self.tasks.resize(kind.occupations.len(), Task::default());
        self.hands.clear();
        for (position, job) in jobs.in_group(group).enumerate() {
            let hire = job.term.and_then(|term| plan.hires[term.get()]);
            let (rank, called, pay) = match hire {
                None => (0, 0, Pay::Day(0)),
                Some(Hire::Term) => (1, 0, Pay::Day(0)),
                Some(Hire::Retained) => continue,
                Some(Hire::Day(_) | Hire::Piece(_)) if !may_call => continue,
                Some(Hire::Day(pay)) => (CALLED, job.called, Pay::Day(pay)),
                Some(Hire::Piece(pay)) => (CALLED, job.called, Pay::Piece(pay)),
            };
            let occupation = kind.posts[usize::from(job.post)];
            self.tasks[occupation].has_hands = true;
            let minutes = plan
                .working_day
                .left(job.minutes, kind.id, kind.occupations[occupation]);
            self.hands.push(Hand {
                occupation,
                rank,
                called,
                person: job.person,
                position,
                minutes,
                pay,
                term: job.term,
                household: job.household,
            });
        }
        self.hands.sort_unstable();
    }

    /// Finds what is in the establishment's store. Gives the number of its goods.
    fn look_in_store(&mut self, accounts: &Accounts, account: Handle<Holder>) -> usize {
        self.goods.fill(Stock::default());
        let mut stocked = 0;
        for (Good(good), Quantity(stock)) in accounts.stocks(account) {
            stocked += 1;
            self.goods[usize::from(good)].stock = stock;
        }
        stocked
    }

    /// Settles what the establishment `id` works that day to make what is `wanted` of it: the
    /// batches of each recipe, which it leaves in the orders, and the pace at which they are all
    /// worked. Nobody is called. Gives `None` if there is nothing to work.
    ///
    /// A recipe is left out if an occupation that it takes has nobody who can work, or if it cannot
    /// begin a batch or go on with one that day. Each recipe that is left out changes what the
    /// others need and the time that they get, so the rest is worked out again.
    fn settle(
        &mut self,
        kind: &KindOfDay<'_>,
        id: EstablishmentId,
        wanted: impl Fn(Good) -> Quantity,
    ) -> Option<Pace> {
        self.orders.clear();
        for recipe in &kind.recipes {
            let mut labour = recipe.labour.iter();
            self.orders.push(Order {
                lacks_hands: labour.any(|&(occupation, _)| !self.tasks[occupation].has_hands),
                done: self.in_hand.done(id, recipe.number),
                ..Order::default()
            });
        }
        'plan: while self.plan_batches(kind, &wanted) {
            loop {
                self.add_up(kind);
                let pace = match self.pace() {
                    Ok(pace) => pace,
                    Err(idle) => {
                        for (recipe, order) in kind.recipes.iter().zip(&mut self.orders) {
                            let mut labour = recipe.labour.iter();
                            order.lacks_hands |= order.batches > 0
                                && labour.any(|&(occupation, _)| occupation == idle);
                        }
                        continue 'plan;
                    }
                };
                match self.first_waiting(kind, pace) {
                    Some(waiting) => self.orders[waiting].batches = 0,
                    None => return Some(pace),
                }
            }
        }
        None
    }

    /// Plans the batches of each recipe that would make what is `wanted`, if there were time for
    /// all of them. Gives whether there are any.
    fn plan_batches(&mut self, kind: &KindOfDay<'_>, wanted: impl Fn(Good) -> Quantity) -> bool {
        self.start_over(kind);
        // From the first inputs, so that an input that is made here is known to be.
        for (recipe, order) in kind.recipes.iter().zip(&mut self.orders) {
            let has_inputs = order.done > 0
                || recipe.inputs.iter().all(|&(good, quantity)| {
                    let good = &self.goods[usize::from(good.0)];
                    good.stock >= quantity || good.makers > 0
                });
            order.batches = 0;
            order.is_open = !order.lacks_hands && has_inputs;
            if order.is_open {
                self.goods[usize::from(recipe.product.0.0)].makers += 1;
            }
        }
        // From the last goods, so that all that the establishment uses of a good is known.
        for (recipe, order) in kind.recipes.iter().zip(&mut self.orders).rev() {
            if !order.is_open {
                continue;
            }
            let (good, output) = recipe.product;
            let stock = self.goods[usize::from(good.0)];
            let wanted = i128::from(wanted(good).0).saturating_add(stock.used);
            let lacking = wanted.saturating_sub(stock.stock.into()).max(0);
            order.batches = div_up(lacking, stock.makers.saturating_mul(output.into()));
            // Its other inputs are made for no more batches than those that are not made here allow.
            order.limit(recipe.most(|good| match self.goods[good] {
                Stock {
                    makers: 0, stock, ..
                } => stock.into(),
                _ => i128::MAX,
            }));
            for &(good, quantity) in &recipe.inputs {
                let used = &mut self.goods[usize::from(good.0)].used;
                let uses = order.new_batches().saturating_mul(quantity.into());
                *used = used.saturating_add(uses);
            }
        }
        // From the first inputs again, each recipe taking what it can of what is left.
        let mut any = false;
        for (recipe, order) in kind.recipes.iter().zip(&mut self.orders) {
            if order.batches == 0 {
                continue;
            }
            order.limit(recipe.most(|good| self.goods[good].left));
            let all = Progress {
                begun: order.new_batches(),
                finished: order.batches,
                rest: 0,
            };
            all.apply(recipe, &mut self.goods);
            any |= order.batches > 0;
        }
        any
    }

    /// Forgets all but the stock of the goods that the recipes of its kind use and make.
    fn start_over(&mut self, kind: &KindOfDay<'_>) {
        for recipe in &kind.recipes {
            for &(good, _) in recipe.inputs.iter().chain(&recipe.outputs) {
                let good = &mut self.goods[usize::from(good.0)];
                *good = Stock {
                    stock: good.stock,
                    left: good.stock.into(),
                    ..Stock::default()
                };
            }
        }
    }

    /// The first recipe with work planned of which nothing can be done at a pace, since an earlier
    /// one does not finish its input that day.
    fn first_waiting(&mut self, kind: &KindOfDay<'_>, pace: Pace) -> Option<usize> {
        if pace == Pace::FULL {
            return None;
        }
        self.start_over(kind);
        for (at, (recipe, order)) in kind.recipes.iter().zip(&self.orders).enumerate() {
            let most = recipe.most(|good| self.goods[good].left);
            let progress = order.progress(pace, most);
            if order.batches > 0 && progress == Progress::default() {
                return Some(at);
            }
            progress.apply(recipe, &mut self.goods);
        }
        None
    }

    /// Adds up the planned work of each occupation.
    fn add_up(&mut self, kind: &KindOfDay<'_>) {
        for task in &mut self.tasks {
            *task = Task {
                has_hands: task.has_hands,
                ..Task::default()
            };
        }
        for (recipe, order) in kind.recipes.iter().zip(&self.orders) {
            let work = order.work();
            let minutes: i128 = recipe
                .labour
                .iter()
                .map(|&(_, time)| i128::from(time))
                .sum();
            for &(occupation, time) in &recipe.labour {
                let task = &mut self.tasks[occupation];
                let time = work.saturating_mul(time.into());
                task.time = task.time.saturating_add(time);
                task.work = task.work.saturating_add(work);
                let gain = (time / minutes).saturating_mul(recipe.gain);
                task.gain = task.gain.saturating_add(gain);
            }
        }
    }

    /// The pace at which the planned work can be done, which is that of the occupation with least
    /// time for its part. If an occupation has nobody who can work at it, gives that occupation.
    ///
    /// At a lower pace a hand has less to do, and may no longer be worth their pay. So the pace is
    /// lowered until every occupation has the hands for it.
    fn pace(&self) -> Result<Pace, usize> {
        let mut pace = Pace::FULL;
        loop {
            let before = pace;
            for (occupation, task) in self.tasks.iter().enumerate() {
                if task.time > 0 {
                    let reached = task.cover(self.hands_of(occupation), pace, |_| {});
                    if reached.time == 0 {
                        return Err(occupation);
                    }
                    pace = pace.min(reached);
                }
            }
            if pace == before {
                return Ok(pace);
            }
        }
    }

    /// Puts everybody to work who is needed for the planned work at a pace.
    fn call(&mut self, pace: Pace) {
        let mut at_work = std::mem::take(&mut self.at_work);
        at_work.clear();
        for (occupation, task) in self.tasks.iter().enumerate() {
            task.cover(self.hands_of(occupation), pace, |hand| at_work.push(*hand));
        }
        self.at_work = at_work;
    }

    /// What each who was called has done that day at the establishment `id`.
    fn calls(&self, kind: &KindOfDay<'_>, id: EstablishmentId) -> impl Iterator<Item = Call> {
        let alike = |a: &Hand, b: &Hand| a.occupation == b.occupation;
        self.at_work.chunk_by(alike).flat_map(move |hands| {
            let recipes = kind.recipes.iter().zip(&self.orders).filter(|(recipe, _)| {
                let mut labour = recipe.labour.iter();
                labour.any(|&(occupation, _)| occupation == hands[0].occupation)
            });
            let finished = recipes.map(|(_, order)| order.finished);
            let finished = finished.fold(0, i128::saturating_add);
            let called = hands.iter().enumerate();
            let called = called.filter(|(_, hand)| hand.rank == CALLED);
            called.filter_map(move |(place, hand)| {
                let work = match hand.pay {
                    Pay::Day(_) => Work::Day,
                    Pay::Piece(_) => Work::Batches {
                        finished,
                        place,
                        among: hands.len(),
                    },
                };
                Some(Call {
                    establishment: id,
                    household: hand.household,
                    term: hand.term?,
                    work,
                })
            })
        })
    }

    /// The people with an occupation, in the order in which they work.
    fn hands_of(&self, occupation: usize) -> impl Iterator<Item = &Hand> {
        let hands = self.hands.iter();
        hands.filter(move |hand| hand.occupation == occupation)
    }

    /// Works the recipes at a pace, with what is in the store.
    fn work(
        &mut self,
        kind: &KindOfDay<'_>,
        id: EstablishmentId,
        account: Handle<Holder>,
        pace: Pace,
        accounts: &mut Accounts,
        rows: &mut Rows,
    ) {
        let account = Account::Holder(account);
        for (recipe, order) in kind.recipes.iter().zip(&mut self.orders) {
            if order.batches == 0 {
                continue;
            }
            // Some of what an earlier recipe had no time to finish may be missing.
            let most = recipe.most(|good| self.goods[good].stock.into());
            let Progress {
                begun,
                finished,
                rest,
            } = order.progress(pace, most);
            order.finished = finished;
            // The accounts refuse no more than a sum that does not fit in 64 bits.
            for &(good, quantity) in &recipe.inputs {
                let used = i64::try_from(begun * i128::from(quantity));
                let used = used.expect("no more is used than is in the store");
                let amount = Amount::Goods(good, Quantity(used));
                let moved =
                    accounts.transfer(account, Account::Production, amount, Category::Production);
                if moved.is_ok() {
                    self.goods[usize::from(good.0)].stock -= used;
                }
            }
            for &(good, quantity) in &recipe.outputs {
                let made = finished.saturating_mul(quantity.into());
                let made = i64::try_from(made).unwrap_or(i64::MAX);
                let amount = Amount::Goods(good, Quantity(made));
                let moved =
                    accounts.transfer(Account::Production, account, amount, Category::Production);
                if moved.is_ok() {
                    self.goods[usize::from(good.0)].stock += made;
                }
            }
            rows.add(recipe.inputs.len() + recipe.outputs.len() + 1);
            let rest = u32::try_from(rest).expect("less than a whole batch is left");
            self.in_hand.set(id, recipe.number, rest);
        }
    }
}

impl Task {
    /// Has the `hands`, in their order, cover the part of the task that is worked at `pace`, and
    /// gives each of those who work on it to `put_to_work`. Gives the pace of the whole task at
    /// which they work.
    fn cover<'a>(
        &self,
        hands: impl Iterator<Item = &'a Hand>,
        pace: Pace,
        mut put_to_work: impl FnMut(&Hand),
    ) -> Pace {
        let needed = pace.of(self.time);
        let mut time = 0;
        for hand in hands {
            if time >= needed {
                break;
            }
            let minutes = i128::from(hand.minutes) * WHOLE;
            if minutes == 0 {
                continue;
            }
            if hand.rank == CALLED && !self.is_worth(hand.pay, minutes.min(needed - time)) {
                continue;
            }
            put_to_work(hand);
            time += minutes;
        }
        if time >= self.time {
            return Pace::FULL;
        }
        Pace {
            time,
            needed: self.time,
        }
    }

    /// Whether what a hand adds to the worth of the goods in some of the time of the task, in
    /// millionths of a minute, is no less than their pay.
    fn is_worth(&self, pay: Pay, time: i128) -> bool {
        match pay {
            Pay::Day(pay) => {
                let gain = self.gain.saturating_mul(time);
                gain >= self.time.saturating_mul(WHOLE).saturating_mul(pay.into())
            }
            Pay::Piece(pay) => self.gain >= self.work.saturating_mul(pay.into()),
        }
    }
}

#[cfg(test)]
pub(super) mod tests;
