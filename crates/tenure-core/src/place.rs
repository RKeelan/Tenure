//! The place: the tables of the city document's features, held in fixed-size blocks behind shared
//! pointers. An edit copies the blocks it changes and no others, so other threads read a consistent
//! version of the place without locks and without copying it.
