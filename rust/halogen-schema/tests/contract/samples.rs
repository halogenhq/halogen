//! Every type reads a value of its definition in the contract and writes the same value back. The values are written
//! from the definitions, so that each property and each member of a union is met without a case of its own.

use std::collections::{BTreeMap, BTreeSet};

use halogen_schema::contract::FILES;
use halogen_schema::props::*;
use halogen_schema::*;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value, json};

use crate::{registry, validator};

// How deep a value goes before it keeps to what its schema requires. Each definition has values of its own.
const DEPTH: usize = 1;

type Write = fn(&Value) -> serde_json::Result<Value>;

macro_rules! types {
    ($($name:ident,)*) => {
        [$((stringify!($name), write_back::<$name> as Write),)*]
    };
}

fn write_back<T: DeserializeOwned + Serialize>(value: &Value) -> serde_json::Result<Value> {
    serde_json::to_value(serde_json::from_value::<T>(value.clone())?)
}

// The contract's files by their names.
struct Contract(BTreeMap<&'static str, Value>);

impl Contract {
    fn read() -> Self {
        let files = FILES.iter();
        Self(
            files
                .map(|(name, json)| (*name, serde_json::from_str(json).unwrap()))
                .collect(),
        )
    }

    // Each definition's name with its file.
    fn definitions(&self) -> BTreeMap<&str, &'static str> {
        self.0
            .iter()
            .flat_map(|(file, contents)| {
                let definitions = contents["$defs"].as_object().unwrap();
                definitions.keys().map(|name| (name.as_str(), *file))
            })
            .collect()
    }

    // What the definition requires alone, then each member of its union with all that it allows.
    fn samples(&self, file: &'static str, name: &str) -> Vec<Value> {
        let definition = &self.0[file]["$defs"][name];
        let members = branches(definition).map_or(1, Vec::len);
        let place = Place {
            file,
            member: Some(0),
            pick: 0,
            is_full: false,
            depth: 0,
        };
        let mut samples = vec![self.write(place, definition)];
        for member in 0..members {
            samples.extend((0..4).map(|pick| {
                let place = Place {
                    member: Some(member),
                    pick,
                    is_full: true,
                    ..place
                };
                self.write(place, definition)
            }));
        }
        samples
    }

    fn write(&self, mut place: Place, schema: &Value) -> Value {
        place.is_full &= place.depth <= DEPTH;
        if let Some(reference) = schema["$ref"].as_str() {
            let (file, pointer) = reference.split_once('#').unwrap();
            if let Some((file, _)) = self.0.get_key_value(file.trim_start_matches("./")) {
                place.file = file;
            }
            return self.write(place, self.0[place.file].pointer(pointer).unwrap());
        }
        if let Some(value) = schema.get("const") {
            return value.clone();
        }
        if let Some(values) = schema["enum"].as_array() {
            return values[place.pick % values.len()].clone();
        }
        let mut value = match (branches(schema), schema["allOf"].as_array()) {
            (Some(members), _) => {
                let is_enum = members.iter().all(|member| member.get("const").is_some());
                let inner = if place.depth > DEPTH && !is_enum { 0 } else { place.pick };
                let member = place.member.take().unwrap_or(inner);
                self.write(place, &members[member % members.len()])
            }
            (None, Some(parts)) => {
                let parts = parts.iter().map(|part| self.write(place, part));
                Value::Object(
                    parts
                        .flat_map(|part| part.as_object().cloned().unwrap_or_default())
                        .collect(),
                )
            }
            (None, None) => self.write_type(place, schema),
        };
        if let Some(object) = value.as_object_mut() {
            object.extend(self.properties(place, schema));
        }
        value
    }

    fn write_type(&self, place: Place, schema: &Value) -> Value {
        let kind = match &schema["type"] {
            Value::Array(kinds) => kinds[place.pick % kinds.len()].as_str(),
            kind => kind.as_str(),
        };
        match kind {
            Some("string") => json!(text(schema)),
            Some("integer") => json!(schema["minimum"].as_i64().unwrap_or(1).max(1)),
            Some("number") => json!(1.5),
            Some("boolean") => json!(place.pick.is_multiple_of(2)),
            Some("null") => Value::Null,
            Some("array") => {
                let deeper = place.deeper();
                if let Some(items) = schema["prefixItems"].as_array() {
                    return items.iter().map(|item| self.write(deeper, item)).collect();
                }
                let count = schema["minItems"].as_u64().unwrap_or(0).max(u64::from(place.is_full));
                (0..count).map(|_| self.write(deeper, &schema["items"])).collect()
            }
            Some("object") => json!({}),
            _ if schema.get("properties").is_some() => json!({}),
            _ if schema.get("pattern").is_some() => json!(text(schema)),
            // Any value.
            _ => json!("draft"),
        }
    }

    fn properties(&self, place: Place, schema: &Value) -> Map<String, Value> {
        let required = |name: &str| {
            schema["required"]
                .as_array()
                .is_some_and(|names| names.contains(&json!(name)))
        };
        // A `not` that requires two properties lets a value have either.
        let left_out = schema["not"]["required"]
            .as_array()
            .map(|names| &names[place.pick % names.len()]);
        let mut object: Map<_, _> = (schema["properties"].as_object().into_iter().flatten())
            .filter(|(name, property)| **property != json!(false) && (place.is_full || required(name)))
            .filter(|(name, _)| left_out != Some(&json!(name)))
            .map(|(name, property)| (name.clone(), self.write(place.deeper(), property)))
            // A type may leave out a list or a map without anything.
            .filter(|(name, value)| required(name) || !is_empty(value))
            .collect();
        for (pattern, property) in schema["patternProperties"].as_object().into_iter().flatten() {
            if place.is_full {
                object.insert(matching(pattern).to_owned(), self.write(place.deeper(), property));
            }
        }
        let values = &schema["additionalProperties"];
        if place.is_full && values.is_object() {
            let name = match schema.get("propertyNames") {
                Some(names) => self.write(place, names).as_str().unwrap().to_owned(),
                None => "12".to_owned(),
            };
            object.insert(name, self.write(place.deeper(), values));
        }
        object
    }
}

#[derive(Clone, Copy)]
struct Place {
    file: &'static str,
    // Which member of the definition's own union to take, until it is taken.
    member: Option<usize>,
    // Which of the values that the schemas inside it list.
    pick: usize,
    is_full: bool,
    depth: usize,
}

impl Place {
    fn deeper(self) -> Self {
        Self {
            member: None,
            depth: self.depth + 1,
            ..self
        }
    }
}

fn branches(schema: &Value) -> Option<&Vec<Value>> {
    schema["oneOf"].as_array().or_else(|| schema["anyOf"].as_array())
}

fn is_empty(value: &Value) -> bool {
    *value == json!([]) || *value == json!({})
}

fn text(schema: &Value) -> &'static str {
    match (schema["format"].as_str(), schema["pattern"].as_str()) {
        (Some("date"), _) => "2026-12-01",
        (Some("date-time"), _) => "2026-12-01T00:00:00Z",
        (Some("uri"), _) => "https://halogen.test/run",
        (_, Some(pattern)) => matching(pattern),
        // A key binding too, and one character for a separator.
        _ => "p",
    }
}

fn matching(pattern: &str) -> &'static str {
    match pattern {
        r"^custom:[a-z0-9]+(-[a-z0-9]+)*$" => "custom:forge-anvil",
        r"^[a-z0-9]+(-[a-z0-9]+)*$" => "csv",
        r"^[a-z0-9_]+(\.[a-z0-9_]+)*$" => "layout.back",
        r"^[a-z][a-z0-9_]*$" => "total",
        r"^[0-9]+$" => "12",
        r"^([1-9][0-9]*d|mtd|qtd|ytd)$" => "30d",
        r"^(/([^~/]|~[01])*)+$" => "/title",
        r"^relationManager:.+$" => "relationManager:comments",
        r"^widget:.+$" => "widget:views",
        _ => panic!("no text for the pattern {pattern}"),
    }
}

#[derive(Default)]
struct Compared {
    // The pointers of the keys that a type writes back, and of those that it leaves out.
    kept: BTreeSet<String>,
    dropped: BTreeSet<String>,
    changed: Vec<String>,
}

impl Compared {
    fn compare(&mut self, pointer: &str, sample: &Value, written: &Value) {
        match (sample, written) {
            (Value::Object(sample), Value::Object(written)) => {
                for (key, value) in sample {
                    let pointer = format!("{pointer}/{key}");
                    if let Some(written) = written.get(key) {
                        self.compare(&pointer, value, written);
                        self.kept.insert(pointer);
                    } else {
                        self.dropped.insert(pointer);
                    }
                }
            }
            (Value::Array(sample), Value::Array(written)) if sample.len() == written.len() => {
                for (sample, written) in sample.iter().zip(written) {
                    self.compare(&format!("{pointer}/-"), sample, written);
                }
            }
            _ if sample != written => self.changed.push(format!("{pointer} {sample} becomes {written}")),
            _ => {}
        }
    }
}

#[test]
fn every_type_reads_a_value_of_its_definition_and_writes_it_back() {
    let contract = Contract::read();
    let definitions = contract.definitions();
    let registry = registry();
    let mut failures = Vec::new();
    for (name, write_back) in types() {
        let file = definitions[name];
        let validator = validator(&registry, &format!("{file}#/$defs/{name}"));
        let mut check = |what: &str, value: &Value| {
            for error in validator.iter_errors(value) {
                failures.push(format!("{name}: {what} {error} at {}", error.instance_path()));
            }
        };
        let mut compared = Compared::default();
        let mut unread = BTreeSet::new();
        for sample in contract.samples(file, name) {
            check("the sample:", &sample);
            match write_back(&sample) {
                Ok(written) => {
                    check("what it writes:", &written);
                    compared.compare("", &sample, &written);
                }
                Err(error) => drop(unread.insert(error.to_string())),
            }
        }
        // A type may leave out a default, and one of the samples has another value.
        let unknown = compared.dropped.difference(&compared.kept);
        failures.extend(unknown.map(|pointer| format!("{name}: {pointer} is dropped")));
        failures.extend(compared.changed.iter().map(|change| format!("{name}: {change}")));
        failures.extend(unread.iter().map(|error| format!("{name}: {error}")));
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn every_definition_has_a_type_or_is_listed_without_one() {
    let contract = Contract::read();
    let types = types();
    let listed: BTreeSet<_> = types
        .iter()
        .map(|(name, _)| *name)
        .chain(WITHOUT_TYPE)
        .chain(MEMBERS)
        .collect();
    assert_eq!(listed, contract.definitions().into_keys().collect());
}

const WITHOUT_TYPE: [&str; 52] = [
    "BroadcastChannel",
    "BroadcastEvent",
    "BuiltinColumnName",
    "BuiltinComponentName",
    "BuiltinFilterName",
    "CaretAwareness",
    "Catalog",
    "CursorPaginator",
    "DiscussionChanged",
    "ErrorResponse",
    "ExportFormat",
    "FileFieldValue",
    "FilterParam",
    "FilterRelationship",
    "FinishStepChunk",
    "GroupParam",
    "HostPageProps",
    "IconNode",
    "IconPrime",
    "ImagePrime",
    "InertiaPage",
    "LucideIcon",
    "LucideVersion",
    "NavigationBadgesChanged",
    "OpenColumn",
    "OpenComponent",
    "OpenFilter",
    "Paginator",
    "PaginatorLink",
    "PrecognitionHeaders",
    "Problem",
    "ProblemError",
    "QueryBuilderRule",
    "QueuedRunProgress",
    "RecordKey",
    "RecordVersion",
    "Records",
    "RecordsChanged",
    "ResponsiveColumnSpan",
    "ResponsiveCount",
    "ResponsiveOrder",
    "SelectOptionPaginator",
    "SimplePaginator",
    "SortParam",
    "StartStepChunk",
    "StepStartMessagePart",
    "TableQueryString",
    "TextFormat",
    "TextPrime",
    "UndoHeaders",
    "ValidationErrorResponse",
    "ValidationErrors",
];

// Members of a union whose Rust enum holds their tag or their name. The union reads them.
const MEMBERS: [&str; 34] = [
    "AbortChunk",
    "ErrorChunk",
    "FinishChunk",
    "MessageMetadataChunk",
    "ScreenChart",
    "ScreenChartData",
    "ScreenRecord",
    "ScreenRecordData",
    "ScreenStats",
    "ScreenStatsData",
    "ScreenTable",
    "ScreenTableData",
    "ScreenText",
    "ScreenWidget",
    "ScreenWidgetData",
    "SharedForm",
    "SharedList",
    "SharedRecord",
    "SharedScreen",
    "SharedSelection",
    "StartChunk",
    "TextDeltaChunk",
    "TextEndChunk",
    "TextMessagePart",
    "TextStartChunk",
    "ToolApprovalRequestChunk",
    "ToolApprovalResponseChunk",
    "ToolInputAvailableChunk",
    "ToolMessagePart",
    "ToolOutputAvailableChunk",
    "ToolOutputDeniedChunk",
    "ToolOutputErrorChunk",
    "UnorderedList",
    "WaitChunk",
];

fn types() -> Vec<(&'static str, Write)> {
    types![
        AcceptedRun,
        AccessTokenItem,
        AccountDeletionState,
        Action,
        ActionGroup,
        ActionItem,
        ActionModal,
        ActionRunResult,
        ActionSize,
        ActionView,
        Actions,
        ActivityChange,
        ActivityEntry,
        ActivityIndexProps,
        ActivityKind,
        ActivityOrigin,
        ActivityOriginKind,
        ActivityPage,
        ActivityRestorePreview,
        ActivityRestoreWrite,
        ActivityRestoredFrom,
        AiAccess,
        AiAccessState,
        AiClientItem,
        AiClientServer,
        AiGrantSummary,
        AiResourceOption,
        AiScope,
        AiTenantOption,
        Alignment,
        AppAuthenticationSecret,
        AppAuthenticationState,
        ApprovalAnswer,
        ApprovalsWrite,
        AspectRatio,
        AssetModule,
        AssistantPanel,
        Auth,
        AuthConfirmPasswordProps,
        AuthEmailVerificationPromptProps,
        AuthLoginProps,
        AuthMultiFactorChallengeProps,
        AuthRegisterProps,
        AuthRequestPasswordResetProps,
        AuthResetPasswordProps,
        AuthSetUpRequiredMultiFactorAuthenticationProps,
        Autocapitalize,
        Autocomplete,
        Board,
        BoardColumn,
        BoardColumnRecords,
        Breadcrumb,
        Broadcasting,
        Builder,
        BuilderBlock,
        BuiltinActionName,
        BuiltinColumn,
        BuiltinComponent,
        BuiltinFilter,
        BulkActionNames,
        BulkActionRun,
        BulkSelection,
        Calendar,
        CalendarView,
        Callout,
        CardRole,
        CellState,
        Chart,
        ChartDataset,
        ChartFilter,
        ChartFilterOption,
        ChartPoint,
        ChartType,
        Checkbox,
        CheckboxColumn,
        CheckboxList,
        CheckboxListOptions,
        CodeEditor,
        CodeEntry,
        CodeKind,
        CollaborationAccepted,
        CollaborationSync,
        CollaborationUpdate,
        CollaborationUpdated,
        Color,
        ColorColumn,
        ColorEntry,
        ColorFormat,
        ColorPicker,
        Column,
        ColumnBase,
        ColumnGroup,
        ColumnLayout,
        ColumnSpan,
        ColumnSummaries,
        Component,
        Conflict,
        ConsentResource,
        ConsentScope,
        ContainerSize,
        ContentLocale,
        Conversation,
        ConversationMessage,
        ConversationMessageMetadata,
        ConversationMessageWrite,
        ConversationMessages,
        ConversationPage,
        ConversationPart,
        ConversationWrite,
        CreatableResource,
        CreatedAccessToken,
        Curve,
        Custom,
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
        DashboardProps,
        DatabaseNotification,
        DatabaseNotificationPage,
        DatabaseNotifications,
        DatabaseNotificationsPosition,
        DateFilter,
        DateFormat,
        DateRange,
        DateRangePicker,
        DateStyle,
        DateTimePicker,
        DefaultSort,
        Density,
        Derive,
        DeriveFrom,
        Device,
        DeviceKind,
        DevicesState,
        Discussion,
        DiscussionAnswer,
        DiscussionAnswerRead,
        DiscussionAnswerStatus,
        DiscussionAssistant,
        DiscussionMailState,
        DiscussionMailWrite,
        DiscussionMessage,
        DiscussionMessageWrite,
        DiscussionPosted,
        DiscussionThread,
        DiscussionUser,
        DropdownPlacement,
        EditSuggestion,
        EditSuggestions,
        EmailAuthenticationState,
        EmptyState,
        EmptyStateComponent,
        EntryAction,
        EntryBase,
        EntryStates,
        EnvironmentIndicator,
        ErrorDenial,
        ErrorNotification,
        ErrorProps,
        ExportColumn,
        Exporter,
        Expr,
        FieldBase,
        FieldFocus,
        FieldPatch,
        FieldSlot,
        Fieldset,
        FileDetails,
        FileDetailsByPath,
        FileEntry,
        FileUpload,
        FileUrls,
        FileViewer,
        Filter,
        FilterBase,
        FilterForm,
        FilterIndicator,
        FilterValue,
        FiltersFormComponent,
        FiltersFormGrid,
        FiltersFormSection,
        FiltersLayout,
        Flash,
        Flex,
        FontFamily,
        FontWeight,
        Form,
        FormAction,
        FormActionResult,
        FormLocales,
        FormStatePatch,
        FormTransform,
        FormattedValue,
        FusedGroup,
        GlobalSearch,
        GlobalSearchResult,
        GlobalSearchResultAction,
        GlobalSearchResultDetail,
        GlobalSearchResultGroup,
        Grid,
        GridDirection,
        Group,
        Hidden,
        HiddenResource,
        HomeGuide,
        Icon,
        IconAlias,
        IconColumn,
        IconElement,
        IconEntry,
        IconNodes,
        IconOptions,
        IconPicker,
        IconPosition,
        IconSize,
        IdleStatus,
        ImageColumn,
        ImageDimensions,
        ImageEntry,
        Impersonation,
        ImportColumn,
        Importer,
        Infolist,
        InputMode,
        Interval,
        KeyValue,
        KeyValueEntry,
        Language,
        LayoutRelationship,
        ListLayout,
        Live,
        LiveField,
        MarkdownEditor,
        MarkdownEditorTool,
        Mask,
        McpScreen,
        McpScreenPanel,
        MenuItem,
        MergeTag,
        MessageChunk,
        MessageRole,
        MessageStatus,
        MultiFactorAuthenticationProviderState,
        MultiFactorAuthenticationState,
        MultiFactorChallengeInput,
        MultiFactorChallengeProvider,
        NamedImage,
        NavigationBadge,
        NavigationGroup,
        NavigationItem,
        NewAccessTokenOptions,
        Notification,
        NotificationDuration,
        NotificationsPosition,
        NumberFormat,
        OauthAuthorizeProps,
        OauthClientInfo,
        OauthServer,
        OneTimeCodeInput,
        Operand,
        Operation,
        OptionForm,
        OptionGroup,
        OptionLabel,
        OptionLabels,
        OptionModals,
        OptionsFrom,
        OptionsSource,
        Outcome,
        Page,
        PageComponent,
        PageError,
        PageHeading,
        PagesShowProps,
        Panel,
        PanelActionResult,
        PanelLayout,
        PanelTenant,
        PanelUser,
        PasswordConfirmation,
        PasswordConfirmationStatus,
        PhoneFormat,
        PhoneInput,
        Planner,
        PlannerHours,
        PlannerRow,
        PlannerView,
        PresenceMember,
        ProgressColumn,
        ProgressEntry,
        ProgressThreshold,
        Proposal,
        ProposalInput,
        ProposalRecord,
        QueryBuilder,
        QueryBuilderProps,
        QueryConstraint,
        QueryConstraintKind,
        QueryFilter,
        QueryOperator,
        QueuedRun,
        Radio,
        RecordAbilities,
        RecordAbility,
        RecordActionState,
        RecordActionStates,
        RecordActionsPosition,
        RecordClick,
        RecordGroup,
        RecordModal,
        RecordNavigation,
        RecordOutcome,
        RecordPage,
        RecordParents,
        RecordPeek,
        RecordUrls,
        RecordVersions,
        RecordView,
        RegisteredPasskey,
        RelationManagerProp,
        RelationManagerTab,
        RelationManagerTable,
        RelationManagerTables,
        Relationship,
        RenderHook,
        RenderHookComponent,
        RepeatableEntry,
        RepeatableEntryColumn,
        Repeater,
        RepeaterColumn,
        Resource,
        ResourceRecord,
        ResourcesCreateProps,
        ResourcesEditProps,
        ResourcesIndexProps,
        ResourcesRelatedProps,
        ResourcesViewProps,
        RevealedValue,
        RevealedValues,
        RichEditor,
        RichEditorBlock,
        RichEditorBlockForm,
        RichEditorBlockPreview,
        RichEditorTool,
        RichEditorToolbarItem,
        RunState,
        RunStatus,
        SaveButton,
        SavedScreen,
        SavedScreenWrite,
        SavedView,
        SavedViewLink,
        SavedViewWrite,
        SavedViews,
        Screen,
        ScreenAggregate,
        ScreenChartType,
        ScreenInterval,
        ScreenOutput,
        ScreenPart,
        ScreenPartData,
        ScreenPartKind,
        ScreenPartView,
        ScreenPartWidth,
        ScreenSize,
        ScreenSource,
        ScreenStat,
        ScreenView,
        ScreensIndexProps,
        ScreensShowProps,
        Section,
        SectionAction,
        SectionFooterAction,
        SectionHeaderAction,
        Select,
        SelectColumn,
        SelectFilter,
        SelectOption,
        SelectPosition,
        SelectTable,
        SharedContext,
        SharedContextLabel,
        SharedProps,
        Sidebar,
        SidebarCollapsible,
        Slider,
        SocialLoginProvider,
        SortLevel,
        SparklineColumn,
        SparklineEntry,
        SplitKey,
        Stat,
        StatComparison,
        StatProgress,
        StatRange,
        StatsOverview,
        Status,
        Step,
        SubNavigationItem,
        SubNavigationPosition,
        Summarizer,
        SummaryKind,
        Tab,
        Table,
        TableDensity,
        TableGroup,
        TableLayout,
        TableQuery,
        TableState,
        TableSummaries,
        TableTab,
        TableTree,
        TableWidgetData,
        Tabs,
        TagsInput,
        TenantItem,
        TenantMenu,
        TernaryFilter,
        TextColor,
        TextColumn,
        TextEntry,
        TextInput,
        TextInputColumn,
        TextInputType,
        TextSize,
        TextState,
        Textarea,
        TimePicker,
        Toggle,
        ToggleButtons,
        ToggleColumn,
        ToolApproval,
        ToolCallRecord,
        ToolCallState,
        ToolOutput,
        ToolSummary,
        ToolUndo,
        ToolbarButtonGroup,
        TrashedFilter,
        TreeSelect,
        UnavailableTime,
        UndoneCall,
        UndoneRun,
        UploadRequest,
        UploadTarget,
        UploadToken,
        UserMenu,
        UserMenuPosition,
        ValueColor,
        ValueFormat,
        ValueIcon,
        ValueLabel,
        Version,
        VerticalAlignment,
        Visibility,
        Widget,
        WidgetData,
        WidgetEmptyState,
        WidgetLink,
        WidgetProp,
        Width,
        Wizard,
    ]
    .into()
}
