//! The support policy has a literal end with `..Default::default()`, so a struct's `Default` holds what
//! its absent keys read as.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::*;

// A struct's name, and where its `Default` disagrees with what it reads.
type Checked = (&'static str, fn() -> Option<String>);

macro_rules! structs {
    ($($name:ty,)*) => {
        [$((stringify!($name), disagreement::<$name> as fn() -> Option<String>),)*]
    };
}

// `T::default()` and what `T` reads from the keys that it requires alone, when the two differ.
fn disagreement<T: Default + PartialEq + Serialize + DeserializeOwned>() -> Option<String> {
    let default = serde_json::to_value(T::default()).expect("a default is JSON");
    let mut required = default.clone();
    if let Value::Object(keys) = &default {
        for key in keys.keys() {
            let mut without = required.clone();
            without.as_object_mut().expect("an object").remove(key);
            if serde_json::from_value::<T>(without.clone()).is_ok() {
                required = without;
            }
        }
    }
    match serde_json::from_value::<T>(required.clone()) {
        Ok(read) if read == T::default() => None,
        Ok(read) => Some(format!(
            "{required} reads as {}, and `Default` is {default}",
            serde_json::to_value(read).expect("what it reads is JSON")
        )),
        Err(error) => Some(format!("{required} doesn't read: {error}")),
    }
}

#[test]
fn a_default_holds_what_the_absent_keys_read_as() {
    let problems: Vec<String> = checked()
        .iter()
        .filter_map(|(name, disagreement)| Some(format!("{name}: {}", disagreement()?)))
        .collect();
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

#[test]
fn every_struct_that_has_a_default_is_checked() {
    let mut declared = BTreeSet::new();
    with_default(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut declared);
    let checked: BTreeSet<String> = checked()
        .iter()
        .map(|(name, _)| name.rsplit("::").next().unwrap_or(name))
        .map(|name| name.split('<').next().unwrap_or(name).trim().to_owned())
        .collect();
    assert_eq!(declared, checked);
}

// The names of the public structs under `directory` that derive or implement `Default`.
fn with_default(directory: &Path, names: &mut BTreeSet<String>) {
    for entry in fs::read_dir(directory).expect("the crate's sources") {
        let path = entry.expect("a source").path();
        if path.is_dir() {
            with_default(&path, names);
            continue;
        }
        let source = fs::read_to_string(&path).expect("a source is text");
        let mut derives = false;
        for line in source.lines() {
            let name = |declaration: &str| {
                let name = declaration.split(|letter: char| !letter.is_alphanumeric()).next();
                name.unwrap_or_default().to_owned()
            };
            if let Some(derived) = line.strip_prefix("#[derive(") {
                derives |= derived.contains("Default");
            } else if let Some(declaration) = line.strip_prefix("pub struct ") {
                let name = name(declaration);
                let implements = [format!(" Default for {name} {{"), format!(" Default for {name}<")];
                if derives || implements.iter().any(|declared| source.contains(declared)) {
                    names.insert(name);
                }
                derives = false;
            } else if line.is_empty() {
                derives = false;
            }
        }
    }
}

fn checked() -> Vec<Checked> {
    structs![
        AssistantPanel,
        ConversationPage,
        Conversation,
        ConversationMessages,
        ConversationMessage,
        ConversationMessageMetadata,
        SharedContextLabel,
        TextMessagePart,
        ToolMessagePart,
        ToolApproval,
        Proposal,
        ProposalRecord,
        ProposalInput,
        ToolSummary,
        ToolUndo,
        UndoneRun,
        ScreenOutput,
        EditSuggestions,
        EditSuggestion,
        ToolCallRecord,
        ConversationMessageWrite,
        SharedRecord,
        SharedList,
        SharedForm,
        SharedScreen,
        ConversationWrite,
        ApprovalsWrite,
        ApprovalAnswer,
        StartChunk,
        TextStartChunk,
        TextDeltaChunk,
        TextEndChunk,
        ToolInputAvailableChunk,
        ToolApprovalRequestChunk,
        ToolApprovalResponseChunk,
        ToolOutputErrorChunk,
        ToolOutputDeniedChunk,
        MessageMetadataChunk,
        WaitChunk,
        Wait,
        ErrorChunk,
        AbortChunk,
        FinishChunk,
        Screen,
        ScreenTable,
        ScreenStats,
        ScreenStat,
        ScreenChart,
        ScreenRecord,
        ScreenWidget,
        ScreenText,
        ScreenView,
        ScreenPartView,
        ScreenStatsData,
        ScreenWidgetData,
        SavedScreen,
        SavedScreenWrite,
        ScreenSource,
        AcceptedRun,
        Action,
        ActionGroup,
        ActionModal,
        ActionRunResult,
        Actions,
        ActivityChange,
        ActivityEntry,
        ActivityPage,
        ActivityRestorePreview,
        ActivityRestoreWrite,
        ActivityRestoredFrom,
        AiAccess,
        AspectRatio,
        AssetModule,
        Board,
        BoardColumn,
        Breadcrumb,
        Builder,
        BuilderBlock,
        Calendar,
        Callout,
        CellState,
        Chart,
        ChartDataset,
        ChartFilter,
        ChartFilterOption,
        ChartPoint,
        Checkbox,
        CheckboxColumn,
        CheckboxList,
        CheckboxListOptions,
        CodeEditor,
        CodeEntry,
        CollaborationAccepted,
        CollaborationSync,
        CollaborationUpdate,
        CollaborationUpdated,
        ColorColumn,
        ColorEntry,
        ColorPicker,
        Column,
        ColumnBase,
        ColumnGroup,
        Component,
        Conflict,
        UndoneCall,
        ConsentResource,
        CreatableResource,
        CustomColumn,
        CustomEntry,
        CustomField,
        CustomFieldUpload,
        CustomFilter,
        CustomLayout,
        Dashboard,
        DashboardLayout,
        DashboardLayoutWidget,
        DashboardLayoutWrite,
        DatabaseNotifications,
        DateFilter,
        DateRangePicker,
        DateTimePicker,
        DefaultSort,
        Discussion,
        DiscussionAnswer,
        DiscussionAnswerRead,
        DiscussionAssistant,
        DiscussionMailState,
        DiscussionMailWrite,
        DiscussionMessage,
        DiscussionMessageWrite,
        DiscussionPosted,
        DiscussionThread,
        DiscussionUser,
        EmptyState,
        EmptyStateComponent,
        EntryAction,
        EntryBase,
        EntryStates,
        ErrorNotification,
        ExportColumn,
        Exporter,
        FieldBase,
        FieldPatch,
        Fieldset,
        FileEntry,
        FileUpload,
        Filter,
        FilterBase,
        FilterForm,
        FilterIndicator,
        FiltersFormGrid,
        FiltersFormSection,
        Flash,
        Flex,
        Form,
        FormLocales,
        ContentLocale,
        FormAction,
        FormActionResult,
        FormStatePatch,
        FusedGroup,
        GlobalSearch,
        GlobalSearchResult,
        GlobalSearchResultAction,
        GlobalSearchResultDetail,
        GlobalSearchResultGroup,
        Grid,
        Group,
        Hidden,
        IconColumn,
        IconEntry,
        IconOptions,
        IconPicker,
        ImageColumn,
        ImageDimensions,
        ImageEntry,
        ImportColumn,
        Importer,
        Infolist,
        KeyValue,
        KeyValueEntry,
        LayoutRelationship,
        Live,
        LiveField,
        MarkdownEditor,
        McpScreen,
        McpScreenPanel,
        MenuItem,
        MergeTag,
        NavigationBadge,
        NavigationGroup,
        NavigationItem,
        NumberFormat,
        OauthAuthorizeProps,
        OauthClientInfo,
        OauthServer,
        OneTimeCodeInput,
        OptionForm,
        OptionGroup,
        OptionModals,
        Page,
        PageHeading,
        Panel,
        PanelActionResult,
        PanelTenant,
        PanelUser,
        PhoneInput,
        Planner,
        PlannerHours,
        ProgressColumn,
        ProgressEntry,
        QueryBuilder,
        QueryBuilderProps,
        QueryFilter,
        Radio,
        RecordActionState,
        RecordPage,
        Relationship,
        RepeatableEntry,
        RepeatableEntryColumn,
        Repeater,
        RepeaterColumn,
        Resource,
        Responsive<u8>,
        RevealedValue,
        RevealedValues,
        RichEditor,
        RichEditorBlock,
        RichEditorBlockForm,
        RichEditorBlockPreview,
        SaveButton,
        Section,
        Select,
        SelectColumn,
        SelectFilter,
        SelectFilterRelationship,
        SelectOption,
        SelectTable,
        Sidebar,
        Slider,
        SparklineColumn,
        SparklineEntry,
        Stat,
        StatComparison,
        StatProgress,
        StatsOverview,
        Step,
        SubNavigationItem,
        Tab,
        Table,
        TableGroup,
        TableTab,
        TableTree,
        TableWidgetData,
        Tabs,
        TagsInput,
        TenantMenu,
        TernaryFilter,
        TextColor,
        TextColumn,
        TextEntry,
        TextInput,
        TextInputColumn,
        Textarea,
        TimePicker,
        Toggle,
        ToggleButtons,
        ToggleColumn,
        ToolbarButtonGroup,
        TrashedFilter,
        TreeSelect,
        UploadToken,
        UserMenu,
        ValueLabel,
        Version,
        Visibility,
        Widget,
        WidgetEmptyState,
        WidgetLink,
        Wizard,
        prime::Image,
        prime::Text,
        prime::UnorderedList,
        props::AccessTokenItem,
        props::AccountDeletionState,
        props::ActivityIndexProps,
        props::ScreensIndexProps,
        props::ScreensShowProps,
        props::AiAccessState,
        props::AiClientItem,
        props::AiClientServer,
        props::AiGrantSummary,
        props::AiResourceOption,
        props::AiTenantOption,
        props::AppAuthenticationSecret,
        props::AppAuthenticationState,
        props::Auth,
        props::AuthConfirmPasswordProps,
        props::AuthEmailVerificationPromptProps,
        props::AuthLoginProps,
        props::AuthMultiFactorChallengeProps,
        props::AuthRegisterProps,
        props::AuthRequestPasswordResetProps,
        props::AuthResetPasswordProps,
        props::AuthSetUpRequiredMultiFactorAuthenticationProps,
        props::Broadcasting,
        props::BoardColumnRecords,
        props::BulkActionNames,
        props::CreatedAccessToken,
        props::DashboardProps,
        props::DatabaseNotificationPage,
        props::Device,
        props::DevicesState,
        props::EmailAuthenticationState,
        props::ErrorDenial,
        props::ErrorProps,
        props::FieldFocus,
        props::FileDetails,
        props::FileDetailsByPath,
        props::FileUrls,
        props::HiddenResource,
        props::HomeGuide,
        props::IdleStatus,
        props::Impersonation,
        props::MultiFactorAuthenticationProviderState,
        props::MultiFactorAuthenticationState,
        props::NamedImage,
        props::NewAccessTokenOptions,
        props::OptionLabels,
        props::PageError,
        props::PagesShowProps,
        props::PasswordConfirmation,
        props::PasswordConfirmationStatus,
        props::PlannerRow,
        props::PresenceMember,
        props::QueuedRun,
        props::RecordAbilities,
        props::RecordActionStates,
        props::RecordGroup,
        props::RecordKeyedProps,
        props::RecordModal,
        props::RecordNavigation,
        props::RecordParents,
        props::RecordUrls,
        props::RecordVersions,
        props::RecordPeek,
        props::RecordView,
        props::RegisteredPasskey,
        props::RelationManagerTab,
        props::RelationManagerTable,
        props::RelationManagerTables,
        props::ResourceRecord,
        props::ResourcesCreateProps,
        props::ResourcesEditProps,
        props::ResourcesIndexProps,
        props::ResourcesRelatedProps,
        props::ResourcesViewProps,
        props::SavedView,
        props::SavedViewLink,
        props::SavedViewWrite,
        props::SavedViews,
        props::SharedProps,
        props::SocialLoginProvider,
        props::SortLevel,
        props::TableQuery,
        props::TableState,
        props::TableSummaries,
        props::TenantItem,
        props::UnavailableTime,
        props::WidgetData,
    ]
    .to_vec()
}
