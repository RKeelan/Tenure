//! What a household needs in a day: the amounts, and the goods that fill each, most preferred
//! first.
//!
//! [`NeedRules`] is read once from the ruleset and works out any household from its standing and
//! the people who eat in it. It draws nothing at random and keeps nothing in the run state.
//! `docs/specs/needs.md` specifies the rules.
//!
//! Which of the goods a household takes, and how many of its needs it can meet, depends on its
//! stores, its money and the day's prices, and is not decided here.

use std::collections::BTreeSet;
use std::ops::Range;

use tenure_core::document::Id;
use tenure_core::fixed::Quantity;
use tenure_core::layers::actors::Sex;
use tenure_core::ruleset::Ruleset;
use tenure_core::ruleset::goods::{Member, Need};
use tenure_core::ruleset::mechanisms::{Declarations, Declared};
use tenure_core::ruleset::society::{
    AgeBounds, Class, Ladder, MAX_DIMENSIONS, Obliged, Sex as RulesetSex, SocietySection, Want,
};
use tenure_core::ruleset::work::{InstitutionKind, Ration};

use crate::population::{PersonRow, Standing};

pub(crate) mod filling;

/// An amount of a need, in millionths of its unit.
///
/// A ladder gives thousandths of a unit for each adult-male equivalent, and equivalents are counted
/// in thousandths, so the amount is exact.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Amount(pub u64);

impl Amount {
    /// The amount for `days` days, of an amount for one.
    #[must_use]
    pub const fn for_days(self, days: u32) -> Self {
        Self(self.0.saturating_mul(days as u64))
    }
}

/// A good that fills a need.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Filler {
    /// The good, as its position among the ruleset's goods.
    pub good: u8,
    /// The quantity of it that fills one unit of the need.
    pub per_unit: Quantity,
    /// When it may not fill the need, and for whom.
    forbidden: Vec<Ban>,
}

/// A mark on which a good is forbidden.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Ban {
    /// The mark, as its position among the calendar's.
    mark: usize,
    /// Those to whom it is forbidden. It is forbidden to everyone if there are none.
    statuses: Vec<Held>,
}

/// A status that a person may hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Held {
    /// The position of its dimension among the ruleset's.
    dimension: usize,
    /// Its position among the statuses of the dimension.
    status: usize,
}

impl Held {
    /// Whether a person whose statuses are `statuses` holds it.
    fn is_among(self, statuses: &[u8; MAX_DIMENSIONS]) -> bool {
        usize::from(statuses[self.dimension]) == self.status
    }
}

impl Filler {
    /// The least quantity of the good that fills `amount` of the need.
    #[must_use]
    pub fn to_fill(&self, amount: Amount) -> Quantity {
        quantity_for(self.per_unit, amount)
    }

    /// Exactly the quantity of the good that fills `amount` of the need, in millionths of a
    /// thousandth of a unit or of an item.
    #[must_use]
    pub fn millionths_to_fill(&self, amount: Amount) -> u128 {
        millionths_for(self.per_unit, amount)
    }

    /// Whether a household may fill the need with the good on a day. `head` are the statuses of
    /// its head, and `is_on` says whether the day is one of those of a mark, which it is given as
    /// a position among the calendar's marks.
    #[must_use]
    pub fn is_allowed(&self, head: &[u8; MAX_DIMENSIONS], is_on: impl Fn(usize) -> bool) -> bool {
        !self.forbidden.iter().any(|ban| {
            let mut statuses = ban.statuses.iter();
            is_on(ban.mark)
                && (ban.statuses.is_empty() || statuses.any(|status| status.is_among(head)))
        })
    }
}

/// Whose ladder of wants people eat by, and whose statuses decide what is forbidden to them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Diet {
    /// The class, as a position among the ruleset's, from 0.
    pub class: u8,
    /// The grade within the class, as a position among the class's, if there is one.
    pub grade: Option<u8>,
    /// The statuses of the head of the household, in each of the ruleset's dimensions.
    pub head: [u8; MAX_DIMENSIONS],
}

/// Something that a household needs in a day.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DailyNeed<'a> {
    /// The need, as its position among the ruleset's needs. A good of an institutional household's
    /// rations is given by itself and has none.
    pub need: Option<usize>,
    /// How much of it the household needs in the day.
    pub amount: Amount,
    /// The goods that fill it, in the household's order of preference. There is one at least.
    pub goods: &'a [Filler],
    /// The marks on whose days the household has the need, as positions among the calendar's. It
    /// has it every day if there are none.
    pub marks: &'a [usize],
    /// Whether it is on a rung up to which the household's ladder protects consumption.
    pub is_protected: bool,
}

impl DailyNeed<'_> {
    /// Whether the household has the need on a day, where `is_on` says whether the day is one of
    /// those of a mark, given as a position among the calendar's marks.
    #[must_use]
    pub fn applies(&self, is_on: impl Fn(usize) -> bool) -> bool {
        self.marks.is_empty() || self.marks.iter().any(|&mark| is_on(mark))
    }
}

/// The rules of a ruleset for what households need in a day.
pub struct NeedRules {
    /// The bands of the scale, with the thousandths of a man's consumption of each.
    scale: Vec<(People, u32)>,
    /// What each class needs, in the ruleset's order.
    classes: Vec<ClassNeeds>,
    /// The rations of each kind of institutional household, in the ruleset's order.
    institutions: Vec<Rations>,
}

/// People of a sex, if one is given, and of a range of ages in years.
struct People {
    sex: Option<Sex>,
    ages: Range<u32>,
}

/// What the households of a class need.
struct ClassNeeds {
    /// The wants of a household whose grade has no ladder of its own, or that has no grade.
    class: Wants,
    /// The grade that a household without one is taken to be in, as its position. There is one
    /// only where the class has no ladder of its own.
    unplaced: Option<usize>,
    /// The wants of each grade that has a ladder of its own.
    grades: Vec<Option<Wants>>,
}

/// What a ladder of wants has of needs and goods, lowest first.
#[derive(Default)]
struct Wants {
    needs: Vec<LadderNeed>,
    /// The goods that it gives by the year, each with the quantity a year.
    yearly: Vec<(u8, Quantity)>,
    /// Whether it protects consumption up to some rung.
    protects: bool,
}

/// A rung of a ladder of wants that is for a need.
struct LadderNeed {
    need: usize,
    /// Thousandths of a unit of the need for each adult-male equivalent.
    quantity: u64,
    /// The households that must meet it before any other.
    obliged: Vec<Obligation>,
    marks: Vec<usize>,
    goods: Vec<Filler>,
    /// Whether it is the rung up to which the ladder protects consumption, or one below it.
    is_protected: bool,
}

/// What puts a household under an obligation to meet a rung before any other.
enum Obligation {
    /// A status that its head holds.
    Status(Held),
    /// Its grade, as the position among those of the class.
    Grade(usize),
}

/// The daily rations of a kind of institutional household.
#[derive(Default)]
struct Rations {
    /// The goods of all of them. One unit of what each fills is a unit of the good.
    goods: Vec<Filler>,
    /// Who has each ration, and the quantities of its goods, each with its place in `goods`. A
    /// person has the first that they are among those of.
    rations: Vec<(People, Vec<(usize, u32)>)>,
}

impl NeedRules {
    /// Reads the rules of a ruleset.
    #[must_use]
    pub fn read(ruleset: &Ruleset) -> Self {
        let mechanisms = &ruleset.mechanisms;
        let bands = mechanisms.society.scale.iter();
        let classes = mechanisms.society.classes.iter();
        let kinds = mechanisms.work.institutional_households.iter();
        Self {
            scale: bands
                .map(|band| (People::new(band.sex, band.age.as_ref()), band.share.get()))
                .collect(),
            classes: classes
                .map(|class| ClassNeeds::read(ruleset, class))
                .collect(),
            institutions: kinds.map(|kind| Rations::read(ruleset, kind)).collect(),
        }
    }

    /// Puts in `needs`, in place of what it held, what a household needs on the day `day` of the
    /// run. An ordinary household's needs are in the order in which it meets them: first those
    /// that its grade or its head's statuses oblige it to meet before any other, and then the
    /// rest, each in the order of its ladder. `needs` can be used again for the next household, so
    /// that a pass allocates once.
    ///
    /// `head` are the statuses of the household's head.
    ///
    /// `eaters` are the people who eat in the household that day: all of its own, but for those
    /// fed elsewhere, and anyone else who eats at its table.
    ///
    /// # Panics
    ///
    /// If the ruleset has no such class or kind of institutional household.
    pub fn of_household<'a>(
        &'a self,
        standing: Standing,
        head: &[u8; MAX_DIMENSIONS],
        eaters: impl IntoIterator<Item = PersonRow>,
        day: u32,
        needs: &mut Vec<DailyNeed<'a>>,
    ) {
        needs.clear();
        match standing {
            Standing::Ordinary { class, grade } => {
                let eaters = eaters.into_iter();
                let each = eaters.map(|eater| self.equivalent(eater.sex, eater.age_on(day)));
                let diet = Diet {
                    class,
                    grade,
                    head: *head,
                };
                self.of_diet(&diet, each.sum(), needs);
            }
            Standing::Institution { kind } => {
                let rations = &self.institutions[usize::from(kind)];
                needs.extend(rations.goods.chunks(1).map(|good| DailyNeed {
                    need: None,
                    amount: Amount(0),
                    goods: good,
                    marks: &[],
                    is_protected: false,
                }));
                for eater in eaters {
                    let age = eater.age_on(day);
                    let mut rations = rations.rations.iter();
                    let ration = rations.find(|(people, _)| people.include(eater.sex, age));
                    let goods = ration.map_or(&[][..], |(_, goods)| goods);
                    for &(good, quantity) in goods {
                        // Thousandths of a unit of the good, in millionths.
                        let quantity = u64::from(quantity) * 1000;
                        let amount = &mut needs[good].amount.0;
                        *amount = amount.saturating_add(quantity);
                    }
                }
            }
        }
        needs.retain(|need| need.amount > Amount(0));
    }

    /// Puts in `needs`, in place of what it held, what people who eat by one ladder need in a day,
    /// in the order that [`of_household`](Self::of_household) gives. `equivalents` is what they
    /// all consume, in thousandths of what a man does.
    ///
    /// # Panics
    ///
    /// If the ruleset has no such class.
    pub fn of_diet<'a>(&'a self, diet: &Diet, equivalents: u64, needs: &mut Vec<DailyNeed<'a>>) {
        needs.clear();
        let class = &self.classes[usize::from(diet.class)];
        let wants = class.of_grade(diet.grade);
        let grade = class.grade(diet.grade);
        for obliged in [true, false] {
            let rungs = wants.needs.iter();
            let rungs = rungs.filter(|rung| rung.obliges(&diet.head, grade) == obliged);
            needs.extend(rungs.map(|rung| DailyNeed {
                need: Some(rung.need),
                amount: Amount(rung.quantity.saturating_mul(equivalents)),
                goods: &rung.goods,
                marks: &rung.marks,
                is_protected: rung.is_protected,
            }));
        }
        needs.retain(|need| need.amount > Amount(0));
    }

    /// The goods that the ladder of a household gives by the year, such as shoes, with the quantity
    /// of each a year, in the order of the ladder. An institutional household has none. A flow good
    /// is not among them.
    ///
    /// # Panics
    ///
    /// If the ruleset has no such class.
    #[must_use]
    pub fn yearly_goods(&self, standing: Standing) -> &[(u8, Quantity)] {
        match standing {
            Standing::Ordinary { class, grade } => {
                &self.classes[usize::from(class)].of_grade(grade).yearly
            }
            Standing::Institution { .. } => &[],
        }
    }

    /// Whether the ladder of a household protects its consumption up to some rung before its rents, dues
    /// and levies are paid. An institutional household has no ladder.
    ///
    /// # Panics
    ///
    /// If the ruleset has no such class.
    #[must_use]
    pub fn protects(&self, standing: Standing) -> bool {
        match standing {
            Standing::Ordinary { class, grade } => {
                self.classes[usize::from(class)].of_grade(grade).protects
            }
            Standing::Institution { .. } => false,
        }
    }

    /// The marks on whose days a class has a need or may not fill one with some good, as positions
    /// among the calendar's.
    pub(crate) fn marks(&self) -> BTreeSet<usize> {
        let ladders = self.classes.iter().flat_map(|class| {
            let grades = class.grades.iter().flatten();
            grades.chain([&class.class])
        });
        let mut marks = BTreeSet::new();
        for need in ladders.flat_map(|wants| &wants.needs) {
            marks.extend(&need.marks);
            let bans = need.goods.iter().flat_map(|filler| &filler.forbidden);
            marks.extend(bans.map(|ban| ban.mark));
        }
        marks
    }

    /// What a person of a sex and an age in years consumes, in thousandths of what a man does.
    #[must_use]
    pub fn equivalent(&self, sex: Sex, age: u32) -> u64 {
        let mut bands = self.scale.iter();
        let band = bands.find(|(people, _)| people.include(sex, age));
        band.map_or(1000, |&(_, share)| u64::from(share))
    }
}

impl People {
    fn new(sex: Option<RulesetSex>, ages: Option<&AgeBounds>) -> Self {
        let least = ages.and_then(|ages| ages.at_least.as_ref());
        let below = ages.and_then(|ages| ages.below.as_ref());
        Self {
            sex: sex.map(|sex| match sex {
                RulesetSex::Female => Sex::Female,
                RulesetSex::Male => Sex::Male,
            }),
            ages: least.map_or(0, |least| least.get())..below.map_or(u32::MAX, |below| below.get()),
        }
    }

    fn include(&self, sex: Sex, age: u32) -> bool {
        self.sex.is_none_or(|of| of == sex) && self.ages.contains(&age)
    }
}

impl ClassNeeds {
    fn read(ruleset: &Ruleset, class: &Class) -> Self {
        let read = |ladder: &Ladder| Wants {
            needs: LadderNeed::read_all(ruleset, class, ladder),
            yearly: yearly_goods(ruleset, ladder),
            protects: ladder.protected.is_some(),
        };
        let grades = class.grades.iter().map(|grade| grade.ladder.as_ref());
        let grades: Vec<_> = grades.collect();
        // Every household of a class without a ladder is in a grade that has one, and one that
        // meets no grade's condition is in the last.
        let last = grades.len().checked_sub(1);
        Self {
            class: class.ladder.as_ref().map(read).unwrap_or_default(),
            unplaced: last.filter(|_| class.ladder.is_none()),
            grades: grades.into_iter().map(|ladder| ladder.map(read)).collect(),
        }
    }

    /// The grade that a household is taken to be in, as its position.
    fn grade(&self, grade: Option<u8>) -> Option<usize> {
        grade.map(usize::from).or(self.unplaced)
    }

    fn of_grade(&self, grade: Option<u8>) -> &Wants {
        let grade = self.grade(grade);
        let ladder = grade.and_then(|grade| self.grades[grade].as_ref());
        ladder.unwrap_or(&self.class)
    }
}

impl LadderNeed {
    /// The needs on the rungs of a ladder of the class `class` or of a grade of it, lowest first.
    fn read_all(ruleset: &Ruleset, class: &Class, ladder: &Ladder) -> Vec<Self> {
        let mechanisms = &ruleset.mechanisms;
        let protected = ladder.protected.as_ref();
        let protected = protected.map(|rung| position(&ladder.rungs, rung));
        let mut needs = Vec::new();
        for (place, rung) in ladder.rungs.iter().enumerate() {
            let Want::Need { need, quantity, .. } = &rung.want else {
                continue;
            };
            let at = position(&mechanisms.goods.needs, need);
            let need = mechanisms.goods.needs.get(need.as_str());
            let need = need.expect("loading a ruleset resolves its references");
            let marks = rung.marks.iter();
            needs.push(Self {
                need: at,
                quantity: quantity.get().0.unsigned_abs(),
                obliged: rung
                    .obligatory
                    .iter()
                    .map(|obliged| match obliged {
                        Obliged::Status { status } => {
                            Obligation::Status(held(&mechanisms.society, status))
                        }
                        Obliged::Grade { grade } => {
                            Obligation::Grade(position(&class.grades, grade))
                        }
                    })
                    .collect(),
                marks: marks
                    .map(|mark| position(&mechanisms.time.calendar.marks, mark))
                    .collect(),
                goods: in_order(need, class)
                    .into_iter()
                    .map(|member| Filler::read(ruleset, member))
                    .collect(),
                is_protected: protected.is_some_and(|protected| place <= protected),
            });
        }
        needs
    }

    /// Whether a household of the class must meet the rung before any other, where `head` are the
    /// statuses of its head and `grade` is its grade.
    fn obliges(&self, head: &[u8; MAX_DIMENSIONS], grade: Option<usize>) -> bool {
        self.obliged.iter().any(|obliged| match *obliged {
            Obligation::Status(status) => status.is_among(head),
            Obligation::Grade(of) => grade == Some(of),
        })
    }
}

impl Filler {
    fn read(ruleset: &Ruleset, member: &Member) -> Self {
        let mechanisms = &ruleset.mechanisms;
        let forbidden = member.forbidden.iter().map(|forbidden| Ban {
            mark: position(&mechanisms.time.calendar.marks, &forbidden.mark),
            statuses: forbidden
                .statuses
                .iter()
                .map(|status| held(&mechanisms.society, status))
                .collect(),
        });
        Self {
            good: good_position(ruleset, &member.good),
            per_unit: member.quantity.get(),
            forbidden: forbidden.collect(),
        }
    }
}

impl Rations {
    fn read(ruleset: &Ruleset, kind: &InstitutionKind) -> Self {
        let mut read = Self::default();
        let given = kind.support.as_ref().map_or(&[][..], |own| &own.rations);
        let mut given: Vec<&Ration> = given.iter().collect();
        // What a person eats doesn't depend on their occupation here, so a ration by rank is had
        // only where the group has no other.
        given.sort_by_key(|ration| ration.occupation.is_some());
        let groups = &ruleset.mechanisms.work.labour_groups;
        for ration in given {
            let group = groups.get(ration.group.as_str());
            let group = group.expect("loading a ruleset resolves its references");
            let mut goods = Vec::new();
            for part in &ration.goods {
                let good = good_position(ruleset, &part.good);
                let known = read.goods.iter().position(|filler| filler.good == good);
                let at = known.unwrap_or(read.goods.len());
                if known.is_none() {
                    read.goods.push(Filler {
                        good,
                        per_unit: Quantity(1000),
                        forbidden: Vec::new(),
                    });
                }
                goods.push((at, part.quantity.get()));
            }
            let people = People::new(group.sex, group.age.as_ref());
            read.rations.push((people, goods));
        }
        read
    }
}

/// The least quantity of a good that fills `amount` of a need, where `per_unit` fills one unit.
fn quantity_for(per_unit: Quantity, amount: Amount) -> Quantity {
    let quantity = millionths_for(per_unit, amount).div_ceil(1_000_000);
    Quantity(i64::try_from(quantity).unwrap_or(i64::MAX))
}

/// Exactly that quantity, in millionths of a thousandth of a unit or of an item.
fn millionths_for(per_unit: Quantity, amount: Amount) -> u128 {
    u128::from(amount.0) * u128::from(per_unit.0.unsigned_abs())
}

/// The goods that a ladder gives by the year, lowest first, but for the flow goods.
fn yearly_goods(ruleset: &Ruleset, ladder: &Ladder) -> Vec<(u8, Quantity)> {
    let goods = &ruleset.mechanisms.goods.goods;
    let rungs = ladder.rungs.iter().filter_map(|rung| {
        let Want::Good { good, quantity } = &rung.want else {
            return None;
        };
        let declared = goods.get(good.as_str());
        let declared = declared.expect("loading a ruleset resolves its references");
        (!declared.is_flow()).then(|| (good_position(ruleset, good), quantity.get()))
    });
    rungs.collect()
}

/// The goods that fill a need, in the order in which the households of a class prefer them.
fn in_order<'a>(need: &'a Need, class: &Class) -> Vec<&'a Member> {
    let mut preferences = need.preferences.iter();
    let preference = preferences.find(|preference| preference.classes.contains(&class.id));
    let staple = class.staple.as_ref();
    let staple = staple.filter(|staple| staple.need == need.id);
    let mut members: Vec<_> = need.members.iter().collect();
    // Both sorts leave the order as it was among those they do not tell apart.
    if let Some(preference) = preference {
        members.sort_by_key(|member| preference.order.iter().position(|id| *id == member.good));
    }
    if let Some(staple) = staple {
        members.sort_by_key(|member| {
            if member.good == staple.good {
                0
            } else if member.good == staple.fallback {
                1
            } else {
                2
            }
        });
    }
    members
}

/// The goods that fill the need `id` of animals, in the order of its members. What is forbidden to
/// people is not forbidden to them.
pub(crate) fn fodder(ruleset: &Ruleset, id: &Id) -> Vec<Filler> {
    let need = ruleset.mechanisms.goods.needs.get(id.as_str());
    let need = need.expect("loading a ruleset resolves its references");
    let goods = need.members.iter().map(|member| Filler {
        good: good_position(ruleset, &member.good),
        per_unit: member.quantity.get(),
        forbidden: Vec::new(),
    });
    goods.collect()
}

/// The position of the declaration `id` in its list.
pub(crate) fn position<T: Declared>(declarations: &Declarations<T>, id: &Id) -> usize {
    let position = declarations.iter().position(|one| one.id() == id);
    position.expect("loading a ruleset resolves its references")
}

/// The position of the good `id` among the ruleset's goods.
pub(crate) fn good_position(ruleset: &Ruleset, id: &Id) -> u8 {
    let position = position(&ruleset.mechanisms.goods.goods, id);
    u8::try_from(position).expect("a ruleset has at most 100 goods")
}

/// The default status in each dimension, as a [person's](PersonRow) statuses are held.
///
/// # Panics
///
/// If a dimension has more statuses than a run has room for.
pub(crate) fn default_statuses(ruleset: &Ruleset) -> [u8; MAX_DIMENSIONS] {
    let society = &ruleset.mechanisms.society;
    let mut defaults = [0; MAX_DIMENSIONS];
    for (default, dimension) in defaults.iter_mut().zip(&society.dimensions) {
        let status = held(society, &dimension.default).status;
        *default = u8::try_from(status).expect("a run has room for the statuses of a dimension");
    }
    defaults
}

/// The status `id`, by its positions.
fn held(society: &SocietySection, id: &Id) -> Held {
    let status = society.statuses.get(id.as_str());
    let status = status.expect("loading a ruleset resolves its references");
    let before = society.statuses.iter().take_while(|one| one.id != *id);
    let before = before.filter(|one| one.dimension == status.dimension);
    Held {
        dimension: position(&society.dimensions, &status.dimension),
        status: before.count(),
    }
}

#[cfg(test)]
mod tests;
