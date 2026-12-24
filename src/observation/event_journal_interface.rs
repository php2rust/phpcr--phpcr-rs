//! `PHPCR\Observation\EventJournalInterface`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/Observation/EventJournalInterface.php

use std::any::Any;
use std::fmt;
use std::sync::Arc;

use php2rs_compatibility_tools::value::Thrown;

use crate::observation::EventInterface;

/// An `EventJournal` is an extended Iterator that provides the additional
/// method `skipTo()`.
///
/// All elements in this iterator are of type `EventInterface`.
///
/// When interacting with the journal, you should first call `skipTo` or you
/// risk loading a large amount of events.
///
/// PHPCR Note: This is the only iterator interface we kept, as it adds
/// additional value (performance). This journal is not countable on purpose.
/// There is a potentially high number of events in the system and counting
/// them could be very expensive. `seek()` is an alias of `skipTo()`
/// `rewind()` should only rewind to the last point set in `skipTo`, not the
/// beginning of the whole journal.
pub trait EventJournalInterface: Any + fmt::Debug + Send + Sync {
    /// Skip all elements of the iterator earlier than date.
    ///
    /// If an attempt is made to skip past the last element of the iterator,
    /// no exception is thrown but the subsequent `next()` will fail.
    ///
    /// - `date`: Value that represents the offset in milliseconds from the
    ///   epoch. Keep in mind that typical PHP time functions will give you
    ///   seconds, not milliseconds.
    fn skip_to(&self, date: i64) -> Result<(), Thrown>;
    /// `current()`: the event at the position, or `None` past the end.
    fn current(&self) -> Result<Option<Arc<dyn EventInterface>>, Thrown>;

    /// `key()`: the position, or `None` past the end.
    fn key(&self) -> Result<Option<i64>, Thrown>;

    /// `next()`: moves to the next event.
    fn next(&self) -> Result<(), Thrown>;

    /// `rewind()`: moves to the first event.
    fn rewind(&self) -> Result<(), Thrown>;

    /// `valid()`: whether there is an event at the position.
    fn valid(&self) -> Result<bool, Thrown>;

    /// `seek()`: moves to `position`.
    ///
    /// # Errors
    ///
    /// - `OutOfBoundsException`: if the position is not valid
    fn seek(&self, position: i64) -> Result<(), Thrown>;
}
