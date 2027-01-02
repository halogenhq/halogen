package pages

import (
	"go.laravel.com/inertia"

	"halogenhq.dev/halogen/schema"
)

// ResourcesCreate is the props of a resource's create page,
// Halogen/Resources/Create.
type ResourcesCreate struct {
	ActionBadges        *inertia.Prop                       `json:"actionBadges,omitzero"`
	ActionStates        map[string]schema.RecordActionState `json:"actionStates"`
	FormActions         map[string]schema.RecordActionState `json:"formActions"`
	HeaderActions       []schema.ActionItem                 `json:"headerActions"`
	Heading             *schema.PageHeading                 `json:"heading,omitzero"`
	IconNodes           *inertia.Prop                       `json:"iconNodes,omitzero"`
	OptionLabels        *inertia.Prop                       `json:"optionLabels,omitzero"`
	Resource            *inertia.Prop                       `json:"resource,omitzero"`
	SubNavigation       []schema.SubNavigationItem          `json:"subNavigation,omitzero"`
	SubNavigationBadges *inertia.Prop                       `json:"subNavigationBadges,omitzero"`
}

// Component returns the page's Inertia component.
func (ResourcesCreate) Component() string { return string(schema.PageComponentResourcesCreate) }

// ResourcesEdit is the props of a record's edit page,
// Halogen/Resources/Edit, whose widgets' data and relation managers'
// tables are keyed props.
type ResourcesEdit struct {
	ActionBadges             *inertia.Prop               `json:"actionBadges,omitzero"`
	ActionStates             *inertia.Prop               `json:"actionStates,omitzero"`
	CanView                  *inertia.Prop               `json:"canView,omitzero"`
	Discussion               *inertia.Prop               `json:"discussion,omitzero"`
	DownloadURLs             *inertia.Prop               `json:"downloadUrls,omitzero"`
	EntryURLs                map[string]string           `json:"entryUrls"`
	FileDetails              *inertia.Prop               `json:"fileDetails,omitzero"`
	FileURLs                 *inertia.Prop               `json:"fileUrls,omitzero"`
	FooterWidgets            []schema.Widget             `json:"footerWidgets"`
	FormActions              *inertia.Prop               `json:"formActions,omitzero"`
	HeaderActions            *inertia.Prop               `json:"headerActions,omitzero"`
	HeaderWidgets            []schema.Widget             `json:"headerWidgets"`
	Heading                  *schema.PageHeading         `json:"heading,omitzero"`
	IconNodes                *inertia.Prop               `json:"iconNodes,omitzero"`
	OptionLabels             *inertia.Prop               `json:"optionLabels,omitzero"`
	Presence                 schema.Nullable[string]     `json:"presence,omitzero"`
	Record                   *inertia.Prop               `json:"record,omitzero"`
	RecordNavigation         *inertia.Prop               `json:"recordNavigation,omitzero"`
	RelationManagerBadges    *inertia.Prop               `json:"relationManagerBadges,omitzero"`
	RelationManagers         []schema.RelationManagerTab `json:"relationManagers"`
	RelationManagersCombined *bool                       `json:"relationManagersCombined,omitzero"`
	Resource                 *inertia.Prop               `json:"resource,omitzero"`
	SubNavigation            []schema.SubNavigationItem  `json:"subNavigation,omitzero"`
	SubNavigationBadges      *inertia.Prop               `json:"subNavigationBadges,omitzero"`
}

// Component returns the page's Inertia component.
func (ResourcesEdit) Component() string { return string(schema.PageComponentResourcesEdit) }

// ResourcesIndex is the props of a resource's list,
// Halogen/Resources/Index, whose widgets' data are keyed props.
type ResourcesIndex struct {
	ActionBadges        *inertia.Prop                       `json:"actionBadges,omitzero"`
	ActionStates        map[string]schema.RecordActionState `json:"actionStates"`
	AllSummaries        *inertia.Prop                       `json:"allSummaries,omitzero"`
	BoardColumns        *inertia.Prop                       `json:"boardColumns,omitzero"`
	BulkActions         *inertia.Prop                       `json:"bulkActions,omitzero"`
	Can                 *inertia.Prop                       `json:"can,omitzero"`
	CanCreate           *inertia.Prop                       `json:"canCreate,omitzero"`
	FilterForms         *inertia.Prop                       `json:"filterForms,omitzero"`
	FilterIndicators    *inertia.Prop                       `json:"filterIndicators,omitzero"`
	Filters             *inertia.Prop                       `json:"filters,omitzero"`
	FooterWidgets       []schema.Widget                     `json:"footerWidgets"`
	Groups              *inertia.Prop                       `json:"groups,omitzero"`
	HeaderActions       []schema.ActionItem                 `json:"headerActions"`
	HeaderWidgets       []schema.Widget                     `json:"headerWidgets"`
	Heading             *schema.PageHeading                 `json:"heading,omitzero"`
	IconNodes           *inertia.Prop                       `json:"iconNodes,omitzero"`
	LazyStates          *inertia.Prop                       `json:"lazyStates,omitzero"`
	PageSummaries       *inertia.Prop                       `json:"pageSummaries,omitzero"`
	PlannerRows         *inertia.Prop                       `json:"plannerRows,omitzero"`
	Query               *inertia.Prop                       `json:"query,omitzero"`
	RecordActions       *inertia.Prop                       `json:"recordActions,omitzero"`
	RecordIconNodes     *inertia.Prop                       `json:"recordIconNodes,omitzero"`
	RecordModal         *inertia.Prop                       `json:"recordModal,omitzero"`
	RecordParents       *inertia.Prop                       `json:"recordParents,omitzero"`
	RecordURLs          *inertia.Prop                       `json:"recordUrls,omitzero"`
	RecordVersions      *inertia.Prop                       `json:"recordVersions,omitzero"`
	Records             *inertia.Prop                       `json:"records,omitzero"`
	Resource            *inertia.Prop                       `json:"resource,omitzero"`
	SavedViews          *inertia.Prop                       `json:"savedViews,omitzero"`
	SearchCapped        *inertia.Prop                       `json:"searchCapped,omitzero"`
	Simple              *bool                               `json:"simple,omitzero"`
	SubNavigation       []schema.SubNavigationItem          `json:"subNavigation,omitzero"`
	SubNavigationBadges *inertia.Prop                       `json:"subNavigationBadges,omitzero"`
	TabCounts           *inertia.Prop                       `json:"tabCounts,omitzero"`
}

// Component returns the page's Inertia component.
func (ResourcesIndex) Component() string { return string(schema.PageComponentResourcesIndex) }

// ResourcesRelated is the props of a record's page of its related records,
// Halogen/Resources/Related, whose relation manager's table is a keyed
// prop.
type ResourcesRelated struct {
	Breadcrumbs         []schema.Breadcrumb        `json:"breadcrumbs"`
	IconNodes           *inertia.Prop              `json:"iconNodes,omitzero"`
	Record              schema.ResourceRecord      `json:"record"`
	Relation            schema.RelationManagerTab  `json:"relation"`
	Resource            *inertia.Prop              `json:"resource,omitzero"`
	SubNavigation       []schema.SubNavigationItem `json:"subNavigation,omitzero"`
	SubNavigationBadges *inertia.Prop              `json:"subNavigationBadges,omitzero"`
	Title               string                     `json:"title"`
}

// Component returns the page's Inertia component.
func (ResourcesRelated) Component() string { return string(schema.PageComponentResourcesRelated) }

// ResourcesView is the props of a record's View page,
// Halogen/Resources/View, whose widgets' data and relation managers'
// tables are keyed props. LazyEntries holds an optional prop per lazy
// section of the infolist, by the section's key.
type ResourcesView struct {
	ActionBadges *inertia.Prop           `json:"actionBadges,omitzero"`
	ActionStates *inertia.Prop           `json:"actionStates,omitzero"`
	Activity     *inertia.Prop           `json:"activity,omitzero"`
	ActivityURL  schema.Nullable[string] `json:"activityUrl,omitzero"`
	AIAccess     *inertia.Prop           `json:"aiAccess,omitzero"`
	CanView      bool                    `json:"canView"`
	Discussion   *inertia.Prop           `json:"discussion,omitzero"`
	DownloadURLs *inertia.Prop           `json:"downloadUrls,omitzero"`
	// EntryIcons are the drawings of the icons that the record's values name, for IconNodes.
	EntryIcons               schema.IconNodes            `json:"-"`
	EntryURLs                map[string]string           `json:"entryUrls"`
	FileDetails              *inertia.Prop               `json:"fileDetails,omitzero"`
	FileURLs                 *inertia.Prop               `json:"fileUrls,omitzero"`
	FooterWidgets            []schema.Widget             `json:"footerWidgets"`
	HasActivity              *bool                       `json:"hasActivity,omitzero"`
	HeaderActions            *inertia.Prop               `json:"headerActions,omitzero"`
	HeaderWidgets            []schema.Widget             `json:"headerWidgets"`
	Heading                  *schema.PageHeading         `json:"heading,omitzero"`
	IconNodes                *inertia.Prop               `json:"iconNodes,omitzero"`
	LazyEntries              inertia.Props               `json:"lazyEntries,omitzero"`
	OptionLabels             *inertia.Prop               `json:"optionLabels,omitzero"`
	Record                   schema.ResourceRecord       `json:"record"`
	RecordNavigation         *inertia.Prop               `json:"recordNavigation,omitzero"`
	RelationManagerBadges    *inertia.Prop               `json:"relationManagerBadges,omitzero"`
	RelationManagers         []schema.RelationManagerTab `json:"relationManagers"`
	RelationManagersCombined *bool                       `json:"relationManagersCombined,omitzero"`
	Resource                 *inertia.Prop               `json:"resource,omitzero"`
	SubNavigation            []schema.SubNavigationItem  `json:"subNavigation,omitzero"`
	SubNavigationBadges      *inertia.Prop               `json:"subNavigationBadges,omitzero"`
}

// Component returns the page's Inertia component.
func (ResourcesView) Component() string { return string(schema.PageComponentResourcesView) }
