//! `PHPCR\Observation\ObservationManagerInterface`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/Observation/ObservationManagerInterface.php

use std::any::Any;
use std::fmt;
use std::sync::Arc;

use php2rs_compatibility_tools::value::Thrown;

use crate::iter::Iter;
use crate::observation::{EventFilterInterface, EventJournalInterface, EventListenerInterface};

/// The `ObservationManager` object.
///
/// Acquired via `WorkspaceInterface::getObservationManager()`. Provides the
/// event journal and allows to register and unregister event listeners.
///
/// Note: Event listeners will need some sort of polling mechanism that is
/// specific to your implementation. Consult your PHPCR implementation
/// documentation to learn how to use event listeners. Alternatively, you can
/// simply use `getEventJournal` to find events.
///
/// The Traversable interface enables the implementation to be addressed with
/// foreach. `ObservationManager` has to implement either `\IteratorAggregate`
/// or `\Iterator`. The iterator is equivalent to
/// `getRegisteredEventListeners()` returning a list of all registered event
/// listeners. The iterator keys have no significant meaning.
pub trait ObservationManagerInterface: Any + fmt::Debug + Send + Sync {
    /// Adds an event listener that listens for the events specified by the
    /// passed `EventFilterInterface`.
    ///
    /// In addition to the `EventFilter`, the set of events reported will be
    /// further filtered by the access rights of the current Session.
    ///
    /// See `EventFilter` for a description of the filtering parameters
    /// available.
    ///
    /// The filter of an already-registered `EventListener` can be changed at
    /// runtime by re-registering the same `EventListener` object (i.e. the
    /// same actual Java object) with a new filter. The implementation must
    /// ensure that no events are lost during the changeover.
    ///
    /// In addition to the filters placed on a listener above, the scope of
    /// observation support, in terms of which parts of a workspace are
    /// observable, may also be subject to implementation-specific
    /// restrictions. For example, in some repositories observation of changes
    /// in the `jcr:system` subgraph may not be supported.
    ///
    /// # Errors
    ///
    /// - `RepositoryException`: if an error occurs
    fn add_event_listener(
        &self,
        listener: &Arc<dyn EventListenerInterface>,
        filter: Option<&Arc<dyn EventFilterInterface>>,
    ) -> Result<(), Thrown>;

    /// Deregisters an event listener.
    ///
    /// A listener may be deregistered while it is being executed. The
    /// deregistration method will block until the listener has completed
    /// executing. An exception to this rule is a listener which deregisters
    /// itself from within the `onEvent` method. In this case, the
    /// deregistration method returns immediately, but deregistration will
    /// effectively be delayed until the listener completes.
    ///
    /// - `listener`: the listener to deregister
    ///
    /// # Errors
    ///
    /// - `RepositoryException`: if an error occurs
    fn remove_event_listener(
        &self,
        listener: &Arc<dyn EventListenerInterface>,
    ) -> Result<(), Thrown>;

    /// Returns all event listeners that have been registered through this
    /// session.
    ///
    /// If no listeners have been registered, an empty iterator is returned.
    ///
    /// Returns implementing `SeekableIterator` and Countable. Keys have no
    /// meaning.
    ///
    /// # Errors
    ///
    /// - `RepositoryException`: if an error occurs
    fn get_registered_event_listeners(
        &self,
    ) -> Result<Iter<Arc<dyn EventListenerInterface>>, Thrown>;

    /// Sets the user data information that will be returned by
    /// `EventInterface::getUserData()`.
    ///
    /// - `user_data`: the user data
    ///
    /// # Errors
    ///
    /// - `RepositoryException`: if an error occurs
    fn set_user_data(&self, user_data: &str) -> Result<(), Thrown>;

    /// Retrieves the event journal for this workspace.
    ///
    /// If journaled observation is not supported for this workspace, null is
    /// returned.
    ///
    /// Events returned in the `EventJournal` instance will be filtered
    /// according to the parameters set on the `EventFilter` that is passed to
    /// this method.
    ///
    /// Additionally, the current session's access restrictions as well as any
    /// additional restrictions specified through implementation-specific
    /// configuration will also affect the set of returned events.
    ///
    /// Returns an `EventJournal` (or null).
    ///
    /// # Errors
    ///
    /// - `RepositoryException`: if an error occurs
    fn get_event_journal(
        &self,
        filter: Option<&Arc<dyn EventFilterInterface>>,
    ) -> Result<Option<Arc<dyn EventJournalInterface>>, Thrown>;

    /// Creates an `EventFilter` that can then be configured and passed to the
    /// method `addEventListener`.
    fn create_event_filter(&self) -> Result<Arc<dyn EventFilterInterface>, Thrown>;

    /// `foreach` over the object: the registered event listeners.
    fn get_iterator(&self) -> Result<Iter<Arc<dyn EventListenerInterface>>, Thrown>;
}
