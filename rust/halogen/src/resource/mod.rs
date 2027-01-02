mod additions;
mod answer;
pub(crate) mod attributes;
mod box_ability;
mod capabilities;
mod configuration;
pub(crate) mod decisions;
mod declared;
pub(crate) mod engine;
mod exposure;
mod headers;
pub(crate) mod keys;
mod labels;
mod lens;
mod model_resource;
mod narrowing;
mod option_labels;
mod options;
pub(crate) mod pages;
mod parent;
mod projection;
mod record;
mod record_view;
mod replaced;
mod results;
mod seen;
pub(crate) mod select_table;
mod table_query;
pub(crate) mod unseen;
mod write;
pub(crate) mod writes;

use std::future::Future;
use std::pin::Pin;

pub(crate) use self::additions::{AiOpening, ResourcesWith, add as add_to_resources};
pub use self::additions::{ColumnValues, PanelColumn, PanelFilter, PanelFilters, ResourceAdditions};
pub(crate) use self::answer::{Asker, DeclarationId, PageAnswer, PageForm};
pub use self::answer::{Revisions, SchemaAnswer, TableActionsAccess, TableAnswer, UserTable};
pub(crate) use self::box_ability::{AnyAbility, BoxAbility};
#[cfg(feature = "dev-mcp")]
pub use self::capabilities::ResourceDevelopment;
pub(crate) use self::capabilities::Sealed;
pub use self::capabilities::{
    Resource, ResourceActions, ResourceActivityLog, ResourceAuthorization, ResourceCapabilities, ResourceDiscussions,
    ResourceExports, ResourceGlobalSearch, ResourceIdentity, ResourceImports, ResourceNavigation, ResourceReads,
    ResourceSchema, ResourceTenancy, ResourceWrites, RunsOn,
};
pub(crate) use self::configuration::bind_registration;
pub use self::configuration::{ResourceConfiguration, configured_labels, registration_slug};
pub use self::declared::{
    Declared, DeclaredResource, Missing, NavigationFacts, OptionalMethod, OptionalMethods, Policy, RecordMethod,
    RecordPages, Related, ResourceFacts, ResourceParts, TypedResource, UserMethod,
};
pub use self::engine::finders::reaches_nothing;
pub use self::engine::query::ModelQuery;
pub use self::exposure::Exposure;
pub(crate) use self::exposure::{ActionInput, ActionToolSpec, InputMapping, Representation};
pub use self::headers::{PageHeader, PageHeaders, RecordLessPage, TableActions};
pub(crate) use self::keys::key_segment;
pub use self::keys::{decode_key, parse_key};
pub use self::labels::Labels;
pub(crate) use self::lens::{LENSES, lens_items, lens_path, shown_lenses};
pub use self::lens::{Lens, LensSpec, build_lenses};
pub use self::model_resource::{Abilities, ModelResource, RecordAbility, ResourceAbility, ResourcePolicy, SoftDeletes};
pub(crate) use self::narrowing::Choices;
pub use self::narrowing::Narrowing;
pub(crate) use self::option_labels::{default_labels, option_labels, starting_values};
pub(crate) use self::options::Narrow;
pub use self::options::RecordOptions;
pub use self::parent::{ParentRecord, bound_slug, nested_parent};
pub(crate) use self::parent::{bind_parent, outside_trash};
pub(crate) use self::projection::{changed_values, field_name, version_token, view_attributes};
pub use self::projection::{edit_attributes, index_attributes};
pub use self::record::{ErasedRecord, RecordFn};
pub(crate) use self::record_view::{guest_record_view, member_record_view, record_view, schema_form, value_icons};
pub use self::replaced::{CreateWrite, DeleteWrite, ReplacedCreate, ReplacedDelete, ReplacedSave, SaveWrite};
pub use self::results::{Conflict, FormRecord, IndexRecords, Preview, Reordering, SavedRecord, Update, ViewedRecords};
pub use self::seen::{PageReader, ProgramReader, Reader, Seen};
pub use self::table_query::TableQuery;
pub(crate) use self::table_query::{UnreadQuery, asked_text};
pub use self::write::Write;
pub(crate) use self::write::WriteKind;

/// The boxed future that the methods of a resource's capabilities return, of a `laravel::Result<T>`.
pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = laravel::Result<T>> + Send + 'a>>;
