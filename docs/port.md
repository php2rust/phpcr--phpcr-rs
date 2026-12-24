# PHPCR

A port of `phpcr/phpcr` 2.1.14 (`164715db`): the interfaces of the PHP
Content Repository (JSR-283, JCR 2.0) and its few classes. MIT; PHPCR
source and tests copyright Liip and others. Unofficial, not affiliated
with or endorsed by the PHPCR project.

```rust
use std::sync::Arc;

use php_value::Thrown;
use php2rust_phpcr::{Item, NodeInterface, SessionInterface};

/// The titles of the child nodes of `/articles`.
fn titles(session: &dyn SessionInterface) -> Result<Vec<String>, Thrown> {
    let articles: Arc<dyn NodeInterface> = session.get_node("/articles", -1)?;
    let mut titles = Vec::new();
    for entry in articles.get_iterator()? {
        let (_name, article) = entry?;
        for title in article.get_property("title")?.get_string()?.into_vec() {
            titles.push(String::from_utf8_lossy(title.as_bytes()).into_owned());
        }
    }
    Ok(titles)
}

fn kind(item: &Item) -> &'static str {
    match item {
        Item::Node(_) => "node",
        Item::Property(_) => "property",
    }
}
# let _ = (titles, kind);
```

| Contract | Source | Evidence |
|---|---|---|
| Each interface is a trait with the same methods, in the module of its namespace (`PHPCR\Query\QOM\AndInterface` is `query::qom::AndInterface`), for shared objects: `Arc<dyn Trait>`, `&self`. The methods are synchronous, as in PHP | `src/PHPCR/**/*Interface.php` | Compiled use; the mocks implement them |
| The constants of an interface are in the module of the interface (`node_type::node_type_interface::NT_FILE`) | the same files | `constants_test`: the 264 recorded constants |
| Each exception class is a type that implements `ExceptionClass`: `thrown()` makes a `Thrown` of the class, `is_class_of()` is `catch` with the class; `exception::register()` adds the exception classes of other packages | `src/PHPCR/**/*Exception.php` | `exception_test`: the recorded parents of the 27 classes |
| `LockException::getFailureNodePath()` | `Lock/LockException.php` | `exception_test` |
| `PropertyType`: names, values and `determineType()` | `PropertyType.php` | `PropertyTypeTest`; recorded vectors |
| `OnParentVersionAction` | `Version/OnParentVersionAction.php` | `OnParentVersionActionTest`; recorded vectors |
| `SimpleCredentials`, `GuestCredentials` | the same names | their tests |
| Mocks of the interfaces for tests (feature `mocks`, with `mockall`) | none | used by the tests |

What PHP does with a type test or a union is a Rust type:

- `ItemInterface` as a value is `Item` (a node or a property).
- `string|string[]` filters are `Filter`; `T|T[]` results are `OneOrMany`.
- An iterator (`\Iterator<string, T>`) is `NamedIter<T>`: each entry is a
  `Result`, because an implementation can load it when it is read.
- `foreach` over an object that is `Traversable` is its `get_iterator()`.
- `$constraint instanceof AndInterface` is `constraint.kind()`, which gives
  the object as the interface it implements; the same for operands, join
  conditions and sources.
- `restore()`'s version is `VersionSelector`, `merge()`'s source is
  `MergeSource`, and `getNodes()`'s prefetch is `Prefetch`.
- A node or a property that is the value of a property is
  `node_value()`/`property_value()`; `node_of()`/`property_of()` read it.
- A result can be `None` where the PHP text or an implementation gives
  `null`.

Not reproduced, and so not claimed:

- `determineType()` reads the dates that `php_value`'s `date_create()`
  reads: the JCR form, with an offset or a time zone name. A text that
  starts as a JCR date and goes on with words that only PHP's date parser
  knows (`2010-03-17T16:05:13 +1 day`) is a string here and a date in PHP.
