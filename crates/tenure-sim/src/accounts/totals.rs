//! The totals of what has moved between the accounts in a period.

use super::{AccountKind, Asset, Category};
use crate::digest::Digest;

/// One more than the number of the last category, which is the greatest.
const CATEGORIES: usize = Category::ALL[Category::ALL.len() - 1] as usize + 1;

/// How much of each asset the accounts of each kind paid out and received in a period, by category.
///
/// A transfer between two accounts of one kind is in both what the kind paid and what it received.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Totals {
    /// How many assets there are: money and each good.
    assets: usize,
    /// By the number of the category, then kind of account, then asset.
    paid: Vec<i64>,
    /// In the same order.
    received: Vec<i64>,
}

/// What the accounts of a kind paid out and received of an asset in a category.
pub(super) struct Moved {
    pub(super) category: Category,
    pub(super) kind: AccountKind,
    pub(super) asset: Asset,
    pub(super) paid: i64,
    pub(super) received: i64,
}

/// Two totals and the values that a transfer gives them.
pub(super) struct Entry {
    paid: (usize, i64),
    received: (usize, i64),
}

impl Totals {
    pub(super) fn new(assets: usize) -> Self {
        let cells = CATEGORIES * AccountKind::ALL.len() * assets;
        Self {
            assets,
            paid: vec![0; cells],
            received: vec![0; cells],
        }
    }

    /// How much of an asset the accounts of a kind paid out: base units of money, or the good's
    /// [`Quantity`](tenure_core::fixed::Quantity).
    ///
    /// # Panics
    ///
    /// If the run has no such good.
    #[must_use]
    pub fn paid(&self, category: Category, kind: AccountKind, asset: Asset) -> i64 {
        self.paid[self.cell(category, kind, asset)]
    }

    /// How much of an asset the accounts of a kind received, in the same units.
    ///
    /// # Panics
    ///
    /// If the run has no such good.
    #[must_use]
    pub fn received(&self, category: Category, kind: AccountKind, asset: Asset) -> i64 {
        self.received[self.cell(category, kind, asset)]
    }

    /// What a transfer of `amount` would make of the totals, or `None` if one would overflow.
    pub(super) fn check(
        &self,
        category: Category,
        from: AccountKind,
        to: AccountKind,
        asset: Asset,
        amount: i64,
    ) -> Option<Entry> {
        let paid = self.cell(category, from, asset);
        let received = self.cell(category, to, asset);
        Some(Entry {
            paid: (paid, self.paid[paid].checked_add(amount)?),
            received: (received, self.received[received].checked_add(amount)?),
        })
    }

    pub(super) fn apply(&mut self, entry: &Entry) {
        self.paid[entry.paid.0] = entry.paid.1;
        self.received[entry.received.0] = entry.received.1;
    }

    /// The totals of which either is not zero, by category, then kind of account, then asset.
    pub(super) fn moved(&self) -> impl Iterator<Item = Moved> {
        let kinds = Category::ALL.into_iter().flat_map(|category| {
            let kinds = AccountKind::ALL.into_iter();
            kinds.map(move |kind| (category, kind))
        });
        let moved = kinds.flat_map(move |(category, kind)| {
            let assets = (0..self.assets).map(Asset::at);
            assets.map(move |asset| Moved {
                category,
                kind,
                asset,
                paid: self.paid(category, kind, asset),
                received: self.received(category, kind, asset),
            })
        });
        moved.filter(|moved| moved.paid != 0 || moved.received != 0)
    }

    /// Makes the two totals of a category, a kind of account and an asset what `moved` has.
    pub(super) fn set(&mut self, moved: &Moved) {
        let cell = self.cell(moved.category, moved.kind, moved.asset);
        self.paid[cell] = moved.paid;
        self.received[cell] = moved.received;
    }

    /// Adds the totals to `digest`. A row is a category, a kind and an asset, by number.
    pub(super) fn add_to_digest(&self, digest: &mut Digest) {
        for category in Category::ALL {
            for kind in AccountKind::ALL {
                for asset in (0..self.assets).map(Asset::at) {
                    let row =
                        ((category as u64) << 32) | ((kind as u64) << 16) | asset.index() as u64;
                    let paid = self.paid(category, kind, asset);
                    digest.add("accounts.paid", row, paid.cast_unsigned());
                    let received = self.received(category, kind, asset);
                    digest.add("accounts.received", row, received.cast_unsigned());
                }
            }
        }
    }

    fn cell(&self, category: Category, kind: AccountKind, asset: Asset) -> usize {
        let asset = asset.index();
        assert!(asset < self.assets, "the run has no such good");
        (category as usize * AccountKind::ALL.len() + kind as usize) * self.assets + asset
    }
}
