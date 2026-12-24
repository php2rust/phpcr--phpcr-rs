//! `PHPCR\RepositoryFactoryInterface`.
//!
//! Upstream: phpcr/phpcr src/PHPCR/RepositoryFactoryInterface.php

use std::any::Any;
use std::fmt;
use std::sync::Arc;

use php2rs_compatibility_tools::value::{PhpArray, Thrown};

use crate::RepositoryInterface;

/// `RepositoryFactory` is an interface for factory class implementations for
/// Repositories.
///
/// Classes implementing this interface MUST have a zero-argument
/// constructor. All repository instantiation parameters must be expected as
/// arguments to the `getRepository` method.
///
/// Examples how to obtain repository instances
///
/// ```php
/// $parameters = array('com.vendor.address' => 'vendor://localhost:9999/myrepo');
/// $factory = new \SomeRepository\RepositoryFactory;
/// $repository = $factory->getRepository($parameters);
/// ```
pub trait RepositoryFactoryInterface: Any + fmt::Debug + Send + Sync {
    /// Attempts to establish a connection to a repository using the given
    /// parameters.
    ///
    /// Parameters are passed in an array of key/value pairs. The keys are not
    /// specified by JCR and are implementation specific. However, vendors
    /// should use keys that are namespace qualified in the php style to
    /// distinguish their key names. For example an address parameter might be
    /// `jackalope.jackrabbit_url`.
    ///
    /// The implementation must return null if it does not understand the
    /// given parameters. The implementation may also return null if a default
    /// repository instance is requested (indicated by null parameters) and
    /// this factory is not able to identify a default repository. An
    /// implementation should throw an `RepositoryException` if it is the
    /// right factory but has trouble connecting to the repository.
    ///
    /// Returns the repository for these parameters.
    ///
    /// # Errors
    ///
    /// - `ConfigurationException`: if a required parameter is missing from
    ///   the parameters or an unknown parameter is found in the list
    /// - `RepositoryException`: if no suitable repository is found or another
    ///   error occurs
    fn get_repository(
        &self,
        parameters: Option<&PhpArray>,
    ) -> Result<Option<Arc<dyn RepositoryInterface>>, Thrown>;

    /// Get the list of configuration options that can be passed to
    /// `RepositoryFactoryInterface::getRepository()`.
    ///
    /// The description string should include whether the key is mandatory or
    /// optional.
    fn get_configuration_keys(&self) -> Result<Vec<(String, String)>, Thrown>;
}
