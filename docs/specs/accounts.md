# Accounts of money and goods

All the money and goods of a run are in accounts, and nothing changes what an account holds except a transfer from one account to another. Money and goods are therefore conserved: the sum over all accounts, of money and of each good, is always nothing ([Design](../Design.md), "The economy"). This document specifies the accounts, the transfers, the totals kept of them, and the check. The balances a run starts with are specified in [The run state](run-state.md#money-and-goods-at-the-start). The code is in `crates/tenure-sim/src/accounts.rs` and its submodules.

Labour hours are conserved in the same way ([Mechanisms](mechanisms.md#what-the-mechanisms-require-of-the-simulation)), but are not held in these accounts.

## The accounts

Each holder of money and goods has an account. The holders are the [households](run-state.md#households), the [funds](run-state.md#actors-and-funds) of the corporate actors, the [rural units](run-state.md#rural-units) and the [establishments](run-state.md#establishments). A rural unit has one account for all its people. An actor holds nothing apart from its funds, and one that is seated outside the map has none, so what it receives and pays goes through the outside world's account. A new kind of holder is a new kind of owner and of account, and the transfers are the same for it.

Five accounts are fixed:

- issue, where money is created and destroyed. It also holds the money good that has been turned into money;
- production, where goods come from when they are made, and go when they are used up in making others;
- consumption, where goods go when they are used;
- spoilage, where goods go when they are lost;
- the outside world, which stands for everywhere that is not simulated.

Three limits hold at all times:

- Money enters a run only through issue and the outside world, and goods only through production and the outside world. Issue can therefore be below zero in money, production in goods, and the outside world in both. No other balance is ever below zero. In particular, no more of the money good can be taken from issue than it holds.
- Production, consumption and spoilage hold goods and no money.
- A balance is a 64-bit integer, in base units of money or in the good's thousandths or items.

## Holders

A holder's account is a row of a table, found by its owner, which is a kind of owner and an identifier. A transfer names it by its handle. Once an account is closed its handle addresses nothing, even when another account has taken its slot, and a transfer to or from it is refused.

[Filling a run](run-state.md#accounts) opens an account for each household, each fund, each rural unit and each establishment. From then on, whatever adds an owner to a run opens its account, and whatever removes the owner closes it. Removing a household from the population does not close its account, since the population knows nothing of accounts. An account that still has money or goods cannot be closed. The rule that ends a household says first where they go.

An account takes 36 bytes in the columns of the table, and about 50 in the index that finds it by its owner. At 60,000 households the accounts take about 5 MB, without the stocks and the spare capacity of the columns. That is part of the 64 MB that the design allots to establishments, stocks and shipments ([Design](../Design.md), "The allocation"). At 20,000 establishments, their accounts and opening stocks take about 2.5 MB. At 10,000 rural units with up to 16 goods each, theirs take about 2.3 MB. A city has too few funds for their accounts to matter.

A holder's stocks are rows of a good and a quantity, stored together as the people of a household are ([Tables](run-state.md#tables)). A good that the holder has none of has no row. A stock takes 9 bytes, and a holder has room for the next power of two of them. At 60,000 households with 9 to 16 goods each, stocks take 8.6 MB if each household's opening stocks are given together, so that the next household uses again the room that this one outgrew. Given in another order, they take up to about twice that. A place for each of 100 goods would take 48 MB.

An owner has one account. Goods that lie on a market or in someone else's store stay their owner's ([M17](mechanisms.md#m17-market), [M20](mechanisms.md#m20-store)), and need a second account of the same owner, addressed by the owner and the place where they lie. No goods lie elsewhere, so an account is addressed by its owner alone. A transfer takes an account's handle, however the account is addressed.

## Transfers

A transfer moves an amount of money, or of one good, from one account to another. It has a category, which says what it is for and which of the fixed accounts it uses:

- 0, opening: what a holder has when the run starts, and the money good that issue starts with. It uses issue or production;
- 1, production: goods made, and goods used up in making them. It uses production;
- 2, consumption: goods eaten, burnt, worn out or otherwise used. It uses consumption;
- 3, spoilage: goods lost in store, on the way or in a disaster. It uses spoilage;
- 4, conversion: the money good turned into money at par, or money into it. It uses issue;
- 5, sale: goods sold, and the money paid for them. It uses the outside world;
- 7, wages: what is paid for work, in money or a good. It uses no fixed account;
- 9, rent: the rents and dues on holdings. It uses the outside world;
- 10, levy: the levies that are not dues. It uses the outside world;
- 11, carriage: what is paid for carrying goods. It uses the outside world.

The numbers between are those of [categories that the economy is to add](economy.md#the-categories).

A transfer has its category's fixed account on one side and a holder's account on the other, with three exceptions:

- a sale, a rent, a levy and carriage may also be between two holders;
- wages are always between two holders, of whom the second is a household;
- in opening, production gives issue the stock of the money good that it starts with.

This finds mistakes that would leave the sums at nothing, such as a wage paid from issue, which would create money, and goods that pass between two households as consumption, which would make the totals wrong.

A category's number is never changed or given to another category. A new category takes one of the numbers that the economy lists, or else the next that is free after them.

A transfer is refused, and leaves everything as it was, if:

- either account is closed;
- the two accounts are the same;
- the amount is negative;
- it is of money, and either account holds only goods;
- its category is not for transfers between the two accounts;
- the account that gives has less than the amount, and cannot be below zero in it;
- a balance or a total would not fit in 64 bits.

A good that the ruleset does not have is a mistake in the program, which stops it.

A sale is two transfers made together: goods from an account to the buyer, and money from the buyer to the payee. If either would be refused, neither is made. The payee is named apart from the account that gives the goods, so that goods lying elsewhere can be sold and their owner paid. Where the buyer is the payee, as when a household buys its own share of a day's sales, the goods move and no money does. Conversion at par is made as a sale too, with issue on one side.

The money for a price times a quantity is worked out once, by the rounding rule of `tenure_core::fixed`: to the nearest base unit, with halves rounded to the even one. The same amount then leaves one account and enters the other, so rounding neither creates nor destroys money. How much one transfer covers is for the caller to decide. A market may record each purchase, or move the sum of many at once.

## Totals

Individual transfers are not stored. Each is added into the totals of the current period: how much of each asset, money or a good, the accounts of each kind paid out and received, by category. The kinds of account are the five fixed ones, numbered from 0 in the order above, the household, 5, the fund, 6, the establishment, 7, and the rural unit, 8. These numbers too are permanent. A transfer between two households is in both what households paid and what they received.

Over a period, what the accounts of a kind received less what they paid is the change in what they hold.

The caller ends a period and is given its totals, and the next starts from nothing. The accounts know nothing of the calendar.

The totals leave out two things that the design's reports are divided by:

- district, because no holder is recorded as being in one;
- the kind of actor, the class of household and the kind of establishment. A total of household accounts is of all households together, and so for funds, for establishments and for rural units.

Either one is a finer division of the kind of account. A transfer already finds each holder's row to change its balance, and the division would be read from there. Adding one changes what the totals are listed by, and leaves the transfers and their callers as they are.

## Debts

A debt is not in an account, and is no part of the sums. Settling one is a transfer from the debtor's account to the creditor's. What the debtor cannot pay moves nothing, and stays in the ledger as arrears ([M7](mechanisms.md#m7-obligation)).

## The check

The check adds up money and each good over all accounts, in 128 bits, and reports the first that does not come to nothing. It also reports what the sums would not show:

- a balance below zero in an account that cannot be;
- money in an account that holds only goods;
- a holder with two rows for a good, or a row for one it has none of;
- an account whose owner is not in the run, and an owner in the run without an account.

It reads every account, so tests run it after each day and a run does not. Saving a [snapshot](snapshots.md) runs it once, and so does loading one.

## The digest

The accounts add these columns to [the digest](run-state.md#the-digest):

- `accounts.owner` and `accounts.money`, by the owner's identifier;
- `accounts.stock`, by the owner's identifier with the good's position in bits 53 and up;
- `accounts.fixed`, by the number of the fixed account in bits 16 and up, and the asset below;
- `accounts.paid` and `accounts.received`, by the category in bits 32 and up, the kind of account in bits 16 to 31, and the asset below.

An asset's number is 0 for money, and one more than its position for a good.
