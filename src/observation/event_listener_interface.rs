//! `PHPCR\Observation\EventListenerInterface`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/Observation/EventListenerInterface.php

use std::any::Any;
use std::fmt;
use std::sync::Arc;

use php2rs_compatibility_tools::value::Thrown;

use crate::observation::EventInterface;

/// An event listener.
///
/// An `EventListener` can be registered via the `ObservationManager` object.
/// Event listeners are notified asynchronously, and see events after they
/// occur and the transaction is committed. An event listener only sees events
/// for which the session that registered it has sufficient access rights.
pub trait EventListenerInterface: Any + fmt::Debug + Send + Sync {
    /// This method is called when a bundle of events is dispatched.
    ///
    /// - `events`: the event set received
    fn on_event(&self, events: &[Arc<dyn EventInterface>]) -> Result<(), Thrown>;
}
