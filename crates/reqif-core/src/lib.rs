//! Validate and query ReqIF documents assembled from source fragments.
//!
//! # Loading a document
//!
//! Choose an input adapter for each format, such as `reqif-toml` or `reqif-xml`.
//! For in-memory input, pass a [`source::LoadedSource`] to the adapter's loader.
//! For files, give [`loader::load_resources`] a batch of [`loader::LoadRequest`]s
//! with the appropriate adapters. The batch loader returns fragments or diagnostics
//! in request order, regardless of worker completion order.
//!
//! The loaders produce unvalidated [`store::ResourceStore`] fragments. Pass them
//! together to [`store::Store::join`] to validate one document and resolve
//! cross-resource links. A failed join returns diagnostics and no partial store.
//! Successful validation applies to the supported model profile.
//!
//! # Querying a validated store
//!
//! - [`store::Store::find`] looks up an exact identifier in the joined document's
//!   index of the header and identifiable model nodes. It does not index
//!   alternative IDs or names.
//! - [`store::Store::node`] retrieves a node by its opaque [`store::NodeId`].
//!   Handles belong to the store that returned them. Do not persist them or use
//!   them with another store: a foreign handle may select an unrelated node.
//! - [`store::Store::of_kind`] filters [`store::Store::nodes`] in iteration order
//!   by exact concrete kind. It does not include subclasses or sort by identifier.
//! - [`store::Node::children`] lists containment edges with their roles.
//!   [`store::Node::reference`] returns the first resolved target for a role, if
//!   any. For roles that allow multiple targets, filter
//!   [`store::Node::references`] by role and read each [`store::Reference::resolved`].
//! - [`store::Node::attribute`] reads a stored scalar.
//!   [`store::Node::string`] borrows the text of a string or date-time scalar.
//!
//! # Implementing an adapter
//!
//! [`loader::ResourceLoader`] is the input-adapter trait. Adapters can feed
//! borrowed [`events::Event`]s into a [`store::ResourceBuilder`] through
//! [`events::EventSink`], or retain spanned syntax in
//! [`authoring::AuthoringResource`] for join-time lowering. These construction
//! and syntax types describe unjoined input. Applications that load existing
//! formats or query a document should use the loaders and the read-only
//! [`store::Store`] API rather than depending on adapter syntax or events.

pub mod authoring;
pub mod cursor;
pub mod events;
pub mod loader;
pub mod model;
pub mod source;
pub mod store;
