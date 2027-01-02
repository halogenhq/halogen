package schema

import "encoding/json/jsontext"

// Action is an action a user can run, on a record, on the selected records or on a page. `name` is
// its wire ID, which the server derives from the action's type, such as `publish-selected` for
// `PublishSelected`.
type Action struct {
	// Badge is the badge on the trigger's corner, such as a count.
	Badge *NavigationBadge `json:"badge,omitzero"`
	// Color is the trigger's color.
	Color Color `json:"color,omitzero"`
	// CountBadge is whether the trigger shows a badge that the server reads for each user, which the
	// page's `actionBadges` holds.
	CountBadge *bool `json:"countBadge,omitzero"`
	// DeselectRecordsAfterCompletion is whether a bulk action clears the selection once it has run.
	DeselectRecordsAfterCompletion *bool `json:"deselectRecordsAfterCompletion,omitzero"`
	// ExtraFooterActions is the actions beside the modal's submit button, each of which opens its own
	// modal over this one, starting from this modal's validated input, and runs instead of it.
	ExtraFooterActions []Action `json:"extraFooterActions,omitzero"`
	// RecordModal is whether the modal opens with what `GET {resource}/{key}/action-modal` answers for
	// its record: the input it starts from, its heading and description, or its content's entries.
	RecordModal *bool `json:"recordModal,omitzero"`
	// Icon is the trigger's icon.
	Icon Icon `json:"icon,omitzero"`
	// IconPosition is where the trigger's icon sits beside its label, which defaults to before it.
	IconPosition IconPosition `json:"iconPosition,omitzero"`
	// InModal is whether the action shows its page, such as the record's View page, in a modal over
	// the current page instead of going to it.
	InModal *bool `json:"inModal,omitzero"`
	// ResourceAction is whether the action runs on no record, as a resource's list or create page
	// runs it: at `{resource}/actions/{name}` rather than at a record's or the selection's endpoint.
	ResourceAction *bool `json:"resourceAction,omitzero"`
	// KeyBindings is the keyboard shortcuts that run the action, in one string, each apart by a space,
	// as UI SDK takes them: `mod+s`, or `p mod+shift+p`.
	KeyBindings *string `json:"keyBindings,omitzero"`
	// Label is the trigger's text, and the modal's heading unless `modalHeading` sets another. The
	// default of a built-in action, such as `Delete`, or `New post` for a create, shows in the panel's
	// own words.
	Label string `json:"label"`
	// LabeledFrom is the size of its container from which the trigger shows its label: below it, it is
	// an icon button.
	LabeledFrom ContainerSize `json:"labeledFrom,omitzero"`
	// ModalContent is the entries that the modal shows of the record, above its fields, with their
	// states in the record's [ActionModal].
	ModalContent *Infolist `json:"modalContent,omitzero"`
	// ModalDescription is the text under the heading, which has none unless set.
	ModalDescription *string `json:"modalDescription,omitzero"`
	// ModalHeading is the modal's heading, which defaults to the action's label, followed by the
	// record's title for a record action, as `Publish “Hello”`.
	ModalHeading *string `json:"modalHeading,omitzero"`
	// ModalIcon is the icon beside the heading. A danger action's defaults to a warning sign, and any
	// other has none unless set.
	ModalIcon Icon `json:"modalIcon,omitzero"`
	// ModalIconColor is the color of the icon beside the heading, which defaults to the action's own.
	ModalIconColor Color `json:"modalIconColor,omitzero"`
	// ModalSubmitActionLabel is the label of the button that runs the action, which defaults to the
	// action's label.
	ModalSubmitActionLabel *string `json:"modalSubmitActionLabel,omitzero"`
	// ModalWidth is how wide the modal is at most, set on every action that opens one: unless the
	// action sets another, `md` for a confirmation or a slide-over and `2xl` for a modal with fields,
	// content or footer actions.
	ModalWidth Width `json:"modalWidth,omitzero"`
	// Name is the action's wire ID.
	Name string `json:"name"`
	// Optimistic is the values that each row the action runs on shows at once, by column name, until
	// the server answers: what the action writes, the same on every record, for a bulk action's
	// selected rows and a record action's row alike. A record action whose state has its own
	// `optimistic` shows that instead. A refused run puts the rows back.
	Optimistic map[string]jsontext.Value `json:"optimistic,omitzero"`
	// OptionLabels is the labels of the choices that the modal's selects start with by their
	// defaults, which a field of the modal's `fill` has no use for.
	OptionLabels OptionLabels `json:"optionLabels,omitzero"`
	// Outlined is whether a button shows its color as an outline on the card, rather than filled.
	Outlined *bool `json:"outlined,omitzero"`
	// PastLabel is what the activity log says of a run, as `Approved` for an action labelled
	// `Approve`. It stays on the server.
	PastLabel *string `json:"-"`
	// Queued is whether the action runs on the queue rather than during the request: its run answers
	// at once, and the shared `queuedRuns` prop reports its progress until a notification sums it up. A
	// queued bulk action runs on up to 100,000 records, whatever the table's `maxSelectableRecords` is.
	Queued *bool `json:"queued,omitzero"`
	// RequiresConfirmation is whether the action asks the user to confirm before it runs.
	RequiresConfirmation bool `json:"requiresConfirmation"`
	// RequiresPasswordConfirmation is whether a run needs the user's password, or their second factor,
	// confirmed within the panel's timeout: the renderer asks for it before it sends the run, and a run
	// without it leads to the confirm page.
	RequiresPasswordConfirmation *bool `json:"requiresPasswordConfirmation,omitzero"`
	// RequiresVersion is whether a run carries the version of the record as the page or the row showed
	// it, which the server compares with the record's current one before the action runs: a record
	// action's in its state's `version`, a bulk action's per selected row in the list's
	// `recordVersions`.
	RequiresVersion *bool `json:"requiresVersion,omitzero"`
	// RunURL is the endpoint that a notification's action posts to, which runs a record action there
	// under its authorization and rate limit, or fetches the file that a queued run made, instead of
	// opening a URL.
	RunURL *string `json:"runUrl,omitzero"`
	// Schema is the components of the modal that collects the action's input before it runs.
	Schema []Component `json:"schema,omitzero"`
	// SelectedRecordsField is the field of a record action's input that receives the route keys of the
	// table's selected records when the action runs on a row, as "Copy category to selected" reads
	// them.
	SelectedRecordsField *string `json:"selectedRecordsField,omitzero"`
	// Close is whether a notification's action closes the toast once the user picks it.
	Close *bool `json:"close,omitzero"`
	// MarkAsRead is whether a notification's action marks the notification as read before it
	// opens its URL.
	MarkAsRead *bool `json:"markAsRead,omitzero"`
	// MarkAsUnread is whether a notification's action marks the notification as unread.
	MarkAsUnread *bool `json:"markAsUnread,omitzero"`
	// OpenURLInNewTab is whether the action's URL opens in a new tab.
	OpenURLInNewTab *bool `json:"openUrlInNewTab,omitzero"`
	// Size is the trigger's size, which defaults to `sm`.
	Size ActionSize `json:"size,omitzero"`
	// SlideOver is whether the modal slides over from the side of the page, rather than opening in its
	// middle.
	SlideOver *bool `json:"slideOver,omitzero"`
	// Tooltip is the trigger's tooltip. An icon button shows its label there unless this sets another.
	Tooltip *string `json:"tooltip,omitzero"`
	// URL is the page the action opens instead of running on the server.
	URL *string `json:"url,omitzero"`
	// View is how the trigger shows, when not as its place shows actions: a link in a table's rows, a
	// button in a page's header, an item in a group's menu.
	View ActionView `json:"view,omitzero"`
	// WithoutClosingByClickingAway is whether a click outside the modal leaves it open, rather than
	// closing it.
	WithoutClosingByClickingAway *bool `json:"withoutClosingByClickingAway,omitzero"`
}

// ActionGroup is actions shown together in one dropdown menu, whose trigger is an icon button, or
// for bulk actions a button, unless `view` sets another. A group in the group is a section of the
// menu, set apart from the others by a divider. With `buttonGroup`, the actions show as one row of
// joined buttons instead of a menu.
type ActionGroup struct {
	// Badge is the badge on the trigger's corner, such as a count.
	Badge *NavigationBadge `json:"badge,omitzero"`
	// ButtonGroup is whether the actions show as one row of joined buttons, rather than in a menu.
	ButtonGroup *bool `json:"buttonGroup,omitzero"`
	// Color is the trigger's color.
	Color Color `json:"color,omitzero"`
	// DropdownPlacement is where the menu opens beside its trigger, which defaults to below it, up to
	// its end.
	DropdownPlacement DropdownPlacement `json:"dropdownPlacement,omitzero"`
	// Group is the actions in the menu, and its sections, in order.
	Group []ActionItem `json:"group"`
	// Icon is the trigger's icon, which defaults to an ellipsis on an icon button.
	Icon Icon `json:"icon,omitzero"`
	// IconPosition is where the trigger's icon sits beside its label, which defaults to before it.
	IconPosition IconPosition `json:"iconPosition,omitzero"`
	// Label is the trigger's label, which defaults to "Open actions", or for bulk actions "Bulk
	// actions".
	Label *string `json:"label,omitzero"`
	// LabeledFrom is the size of its container from which the trigger shows its label: below it, it is
	// an icon button.
	LabeledFrom ContainerSize `json:"labeledFrom,omitzero"`
	// MaxHeight is how tall the menu grows, in pixels, before it scrolls, which defaults to the room
	// that the page leaves it.
	MaxHeight *int64 `json:"maxHeight,omitzero"`
	// Outlined is whether a button trigger shows its color as an outline on the card, rather than
	// filled.
	Outlined *bool `json:"outlined,omitzero"`
	// Size is the trigger's size, which defaults to `sm`.
	Size ActionSize `json:"size,omitzero"`
	// Tooltip is the trigger's tooltip.
	Tooltip *string `json:"tooltip,omitzero"`
	// View is how the trigger shows, when not as an icon button, or for bulk actions a button.
	View ActionView `json:"view,omitzero"`
}

// ActionModal is what an action's modal shows of one record, which the modal reads as it opens,
// under the run's authorization: `GET {resource}/{key}/action-modal?action={name}`, or a relation
// manager's `GET {resource}/{key}/relations/{relation}/{related}/action-modal`.
type ActionModal struct {
	// Content is the states of the entries of the action's `modalContent`.
	Content *EntryStates `json:"content,omitzero"`
	// Description is the description, in place of the action's `modalDescription`.
	Description *string `json:"description,omitzero"`
	// Fill is the input that the modal's fields start from, by field, in place of their defaults.
	Fill map[string]jsontext.Value `json:"fill,omitzero"`
	// FooterActions is what each of the action's `extraFooterActions` is on the record for the user, by
	// name: the modal hides a footer action without a state, shows a disabled one with its tooltip, and
	// toasts a denied one's `authorizationNotification` when it is chosen.
	FooterActions map[string]RecordActionState `json:"footerActions,omitzero"`
	// Heading is the heading, in place of the action's `modalHeading`.
	Heading *string `json:"heading,omitzero"`
	// IconNodes is the drawings of the icons that `footerActions` names.
	IconNodes IconNodes `json:"iconNodes,omitzero"`
	// OptionLabels is the labels of the choices that the modal's selects start with.
	OptionLabels OptionLabels `json:"optionLabels,omitzero"`
}

// ActionSize is the size of an action's trigger, as Filament's `Size` sets it.
type ActionSize string

// The values of ActionSize.
const (
	// Smaller than a table row's controls.
	ActionSizeXS ActionSize = "xs"
	// A table row's or a toolbar's control.
	ActionSizeSM ActionSize = "sm"
	// A form's control.
	ActionSizeMD ActionSize = "md"
	// Larger than a form's control.
	ActionSizeLG ActionSize = "lg"
)

// ActionView is how an action's trigger shows, as Filament's `button()`, `link()`, `iconButton()`
// and `badge()` set it.
type ActionView string

// The values of ActionView.
const (
	// A button with the label, and the icon before it.
	ActionViewButton ActionView = "button"
	// A link with the label, and the icon before it.
	ActionViewLink ActionView = "link"
	// The icon alone, named by the label, which is also its tooltip unless another is set.
	ActionViewIconButton ActionView = "iconButton"
	// A badge with the label, in the subtle tint of its color.
	ActionViewBadge ActionView = "badge"
)

// Alignment is how a column's header and cells align their content: at the start of the line, which
// is the default, in its center, or at its end, as numbers do.
type Alignment string

// The values of Alignment.
const (
	// At the start of the line, the left in a left-to-right language.
	AlignmentStart Alignment = "start"
	// In the middle.
	AlignmentCenter Alignment = "center"
	// At the end of the line, the right in a left-to-right language.
	AlignmentEnd Alignment = "end"
)

// Autocapitalize is how a phone's keyboard capitalizes what is typed, the HTML `autocapitalize`
// attribute.
type Autocapitalize string

// The values of Autocapitalize.
const (
	// Nothing is capitalized, as for a code or a handle.
	AutocapitalizeNone Autocapitalize = "none"
	// The first letter of each sentence.
	AutocapitalizeSentences Autocapitalize = "sentences"
	// The first letter of each word, as for a name or a city.
	AutocapitalizeWords Autocapitalize = "words"
	// Every letter, as for a code of capitals.
	AutocapitalizeCharacters Autocapitalize = "characters"
)

// Autocomplete is a token of the HTML `autocomplete` attribute, which tells the browser what it may
// fill an input with (WHATWG HTML, Autofill).
type Autocomplete string

// The values of Autocomplete.
const (
	AutocompleteOff                 Autocomplete = "off"
	AutocompleteOn                  Autocomplete = "on"
	AutocompleteName                Autocomplete = "name"
	AutocompleteHonorificPrefix     Autocomplete = "honorific-prefix"
	AutocompleteGivenName           Autocomplete = "given-name"
	AutocompleteAdditionalName      Autocomplete = "additional-name"
	AutocompleteFamilyName          Autocomplete = "family-name"
	AutocompleteHonorificSuffix     Autocomplete = "honorific-suffix"
	AutocompleteNickname            Autocomplete = "nickname"
	AutocompleteEmail               Autocomplete = "email"
	AutocompleteUsername            Autocomplete = "username"
	AutocompleteNewPassword         Autocomplete = "new-password"
	AutocompleteCurrentPassword     Autocomplete = "current-password"
	AutocompleteOneTimeCode         Autocomplete = "one-time-code"
	AutocompleteOrganizationTitle   Autocomplete = "organization-title"
	AutocompleteOrganization        Autocomplete = "organization"
	AutocompleteStreetAddress       Autocomplete = "street-address"
	AutocompleteAddressLine1        Autocomplete = "address-line1"
	AutocompleteAddressLine2        Autocomplete = "address-line2"
	AutocompleteAddressLine3        Autocomplete = "address-line3"
	AutocompleteAddressLevel4       Autocomplete = "address-level4"
	AutocompleteAddressLevel3       Autocomplete = "address-level3"
	AutocompleteAddressLevel2       Autocomplete = "address-level2"
	AutocompleteAddressLevel1       Autocomplete = "address-level1"
	AutocompleteCountry             Autocomplete = "country"
	AutocompleteCountryName         Autocomplete = "country-name"
	AutocompletePostalCode          Autocomplete = "postal-code"
	AutocompleteCcName              Autocomplete = "cc-name"
	AutocompleteCcNumber            Autocomplete = "cc-number"
	AutocompleteCcExp               Autocomplete = "cc-exp"
	AutocompleteCcCsc               Autocomplete = "cc-csc"
	AutocompleteTransactionCurrency Autocomplete = "transaction-currency"
	AutocompleteTransactionAmount   Autocomplete = "transaction-amount"
	AutocompleteLanguage            Autocomplete = "language"
	AutocompleteBday                Autocomplete = "bday"
	AutocompleteSex                 Autocomplete = "sex"
	AutocompleteTel                 Autocomplete = "tel"
	AutocompleteTelNational         Autocomplete = "tel-national"
	AutocompleteURL                 Autocomplete = "url"
	AutocompletePhoto               Autocomplete = "photo"
)

// Breadcrumb is a link of a page's breadcrumbs: the page above it that it names, such as a record's
// list.
type Breadcrumb struct {
	// Title is the page's name.
	Title string `json:"title"`
	// URL is the page's URL, or none for a page that the user may not open.
	URL *string `json:"url,omitzero"`
}

// CardRole is the place a column takes on a record's card, which shows the few values that tell
// records apart, so that a phone shows five to seven of them at once.
type CardRole string

// The values of CardRole.
const (
	// The card's heading, which opens the record.
	CardRoleTitle CardRole = "title"
	// A line of text under the title.
	CardRoleDescription CardRole = "description"
	// A badge at the card's end, beside the title. Of several, the first with a value, and the others join
	// the facts at the foot.
	CardRoleBadge CardRole = "badge"
	// A short value in the row of facts at the card's foot.
	CardRoleMeta CardRole = "meta"
	// An image at the card's start, beside its lines: a portrait, a cover or a preview that tells the record
	// at a glance.
	CardRoleImage CardRole = "image"
)

// Color is a color from the panel's palette, as Filament names them, or one that the panel
// registers, as "custom:<name>" with a kebab-case name. The renderer maps each one to a theme color
// that works in light and dark mode.
type Color string

// The values of Color.
const (
	// The panel's brand color.
	ColorPrimary Color = "primary"
	// A neutral gray.
	ColorGray Color = "gray"
	// Green, for what went well.
	ColorSuccess Color = "success"
	// Amber, for what needs care.
	ColorWarning Color = "warning"
	// Red, for what failed or destroys.
	ColorDanger Color = "danger"
	// Blue, for what informs.
	ColorInfo Color = "info"
)

// ColumnBase is the props every built-in column has.
type ColumnBase struct {
	// Alignment is how the header and the cells align their content. It defaults to the start.
	Alignment Alignment `json:"alignment,omitzero"`
	// Card is the place the column takes on the card that shows a record where the table's container
	// is too narrow for its rows. Without one, the card leaves the column out, and the record's page
	// shows it.
	Card CardRole `json:"card,omitzero"`
	// Grow is whether the column takes the width that the others leave, in the table and in a split.
	Grow *bool `json:"grow,omitzero"`
	// HeaderTooltip is text shown on hover or focus of the header.
	HeaderTooltip *string `json:"headerTooltip,omitzero"`
	// Label is the header's text.
	Label string `json:"label"`
	// Name is the column the cell shows, which is also the record's key.
	Name string `json:"name"`
	// Searchable is whether the table's search looks in the column.
	Searchable bool `json:"searchable"`
	// SearchableIndividually is whether the column has a search of its own under its header,
	// `search_columns[name]=..`.
	SearchableIndividually *bool `json:"searchableIndividually,omitzero"`
	// Sortable is whether the header sorts the table by the column.
	Sortable bool `json:"sortable"`
	// Toggleable is whether the user can hide and show the column.
	Toggleable bool `json:"toggleable"`
	// ToggledHiddenByDefault is whether a toggleable column starts hidden, until the user shows it.
	ToggledHiddenByDefault *bool `json:"toggledHiddenByDefault,omitzero"`
	// VerticalAlignment is where the cells' content sits within the height of their rows. It defaults
	// to the middle.
	VerticalAlignment VerticalAlignment `json:"verticalAlignment,omitzero"`
	// VisibleFrom is the size of the table's container from which the column shows. Below it, the
	// column is hidden.
	VisibleFrom ContainerSize `json:"visibleFrom,omitzero"`
	// Width is the column's CSS width, as in `"1%"` or `"12rem"`.
	Width *string `json:"width,omitzero"`
	// WrapHeader is whether the header wraps onto more lines rather than widen the column.
	WrapHeader *bool `json:"wrapHeader,omitzero"`
}

// ColumnGroup is a heading over some of a table's columns, which shows above their own headers.
type ColumnGroup struct {
	// Alignment is how the heading aligns over its columns. It defaults to the center.
	Alignment Alignment `json:"alignment,omitzero"`
	// Columns is the names of the columns under the heading, in order.
	Columns []string `json:"columns"`
	// Label is the heading's text.
	Label string `json:"label"`
	// WrapHeader is whether the heading wraps onto more lines rather than widen its columns.
	WrapHeader *bool `json:"wrapHeader,omitzero"`
}

// ColumnLayout is a part of a table's columns layout, which lays each record out as a card of its
// columns rather than as a row of cells: a column, or a layout of parts, as Filament's `Split`,
// `Stack` and `Panel`.
//
// Its branches share one struct, told apart by type.
type ColumnLayout struct {
	Type ColumnLayoutType `json:"type"`
	// Name is the column's name, as the table's `columns` hold it.
	Name *string `json:"name,omitzero"`
	// Components is the parts, in order.
	Components []ColumnLayout `json:"components,omitzero"`
	// From is the size of their container from which the parts sit side by side. Without one, they
	// always do.
	From ContainerSize `json:"from,omitzero"`
	// Alignment is how the parts align across the stack. It defaults to the start.
	Alignment Alignment `json:"alignment,omitzero"`
	// Collapsed is whether a collapsible panel starts collapsed.
	Collapsed *bool `json:"collapsed,omitzero"`
	// Collapsible is whether a button collapses and expands the panel.
	Collapsible *bool `json:"collapsible,omitzero"`
}

// ContainerSize is one of Tailwind's container sizes, from which a [Responsive] value holds in the
// space that the component's container gives it, whatever the window's width: a section in a modal
// and the same section on a page each lay out by their own width.
type ContainerSize string

// The values of ContainerSize.
const (
	// `@xs`, 20rem.
	ContainerSizeXS ContainerSize = "xs"
	// `@sm`, 24rem.
	ContainerSizeSM ContainerSize = "sm"
	// `@md`, 28rem.
	ContainerSizeMD ContainerSize = "md"
	// `@lg`, 32rem.
	ContainerSizeLG ContainerSize = "lg"
	// `@xl`, 36rem.
	ContainerSizeXL ContainerSize = "xl"
	// `@2xl`, 42rem.
	ContainerSize2XL ContainerSize = "2xl"
	// `@3xl`, 48rem.
	ContainerSize3XL ContainerSize = "3xl"
	// `@4xl`, 56rem.
	ContainerSize4XL ContainerSize = "4xl"
	// `@5xl`, 64rem.
	ContainerSize5XL ContainerSize = "5xl"
	// `@6xl`, 72rem.
	ContainerSize6XL ContainerSize = "6xl"
	// `@7xl`, 80rem.
	ContainerSize7XL ContainerSize = "7xl"
)

// Dashboard is a dashboard of the panel: its widgets, and the form of the filters that they read,
// which the query string carries as `filters[name]`.
type Dashboard struct {
	// Columns is the columns that the widgets lay out in. Each spans one unless it sets its
	// `columnSpan`.
	Columns Responsive[int] `json:"columns"`
	// Filters is the form of the dashboard's filters, when it has any.
	Filters *Form `json:"filters,omitzero"`
	// FiltersInModal is whether the filters open in a modal from the page's header, rather than above
	// the widgets.
	FiltersInModal *bool `json:"filtersInModal,omitzero"`
	// HeaderActions is the actions in the dashboard's header that the user sees, which run on no
	// record.
	HeaderActions []ActionItem `json:"headerActions,omitzero"`
	// Layout is how the user arranges the widgets, in a panel that keeps dashboard layouts, unless the
	// dashboard opts out or nobody is logged in.
	Layout *DashboardLayout `json:"layout,omitzero"`
	// PersistFilters is whether the browser remembers the filters that the user applied last, which a
	// visit without filters in its query string returns to.
	PersistFilters *bool `json:"persistFilters,omitzero"`
	// Title is the dashboard's heading and title.
	Title string `json:"title"`
	// URL is the dashboard's URL, the panel's own for its home dashboard, under which its filters'
	// options load (`{url}/fields/{field}/options`) and its header actions run
	// (`{url}/actions/{name}`).
	URL string `json:"url"`
	// V is the schema version, 1 in contract v1.
	V Version `json:"v"`
	// Widgets is the widgets, in order. With a `layout`, those that the user shows, in the user's
	// order and widths.
	Widgets []Widget `json:"widgets"`
}

// DashboardLayout is how a user arranges a dashboard: the widgets that they may add to it, and where a
// change goes.
type DashboardLayout struct {
	// Hidden is the widgets that the dashboard offers and doesn't show, in their declared order.
	Hidden []Widget `json:"hidden"`
	// Customized is whether the user has a layout of their own, which `DELETE {url}` drops.
	Customized *bool `json:"customized,omitzero"`
	// URL is the URL that takes a [DashboardLayoutWrite] by `PUT`, and `DELETE` to go back to the
	// declared layout. Both answer with a redirect to the page that sent them.
	URL string `json:"url"`
}

// DashboardLayoutWidget is a widget that a dashboard layout shows.
type DashboardLayoutWidget struct {
	// ColumnSpan is the width that the user chose, or none to keep the one that the widget has.
	ColumnSpan *ColumnSpan `json:"columnSpan,omitzero"`
	// Name is the widget's `name`.
	Name string `json:"name"`
}

// DashboardLayoutWrite is the JSON body that arranges a dashboard for its user. A name that the
// dashboard doesn't have, or that the user may not see, is left out without a word. A name in it twice
// is refused.
type DashboardLayoutWrite struct {
	// Hidden is the names of the widgets that it doesn't show.
	Hidden []string `json:"hidden"`
	// Widgets is the widgets that it shows, in their order.
	Widgets []DashboardLayoutWidget `json:"widgets"`
}

// DateFormat is how a [TextColumn] or a text entry shows a timestamp, a date
// or a time of day.
type DateFormat string

// The values of DateFormat.
const (
	// The date without the time, as in "Mar 4, 2026".
	DateFormatDate DateFormat = "date"
	// The date and the time, as in "Mar 4, 2026, 2:30 PM".
	DateFormatDateTime DateFormat = "dateTime"
	// The time without the date, as in "2:30 PM": a timestamp's in the viewer's
	// time zone, and a time of day, as "18:30:00", as it is.
	DateFormatTime DateFormat = "time"
	// How long ago the moment was, or how far ahead it is, as in "3 days ago". More
	// than 30 days away, it is the day, as in "Mar 4", with its year when it isn't
	// this one.
	DateFormatSince DateFormat = "since"
)

// CodeKind is the standard that a code comes from. The renderer writes the code's name in the
// viewer's language.
type CodeKind string

// The values of CodeKind.
const (
	// A name of the IANA time zone database, such as `Asia/Ho_Chi_Minh`, shown with its offset from
	// UTC.
	CodeKindTimeZone CodeKind = "timeZone"
	// A two-letter country code of ISO 3166-1, such as `VN`.
	CodeKindCountry CodeKind = "country"
	// A three-letter currency code of ISO 4217, such as `VND`.
	CodeKindCurrency CodeKind = "currency"
	// A BCP 47 language tag, such as `vi` or `pt-BR`.
	CodeKindLanguage CodeKind = "language"
)

// DateStyle is how long a date or a time is written in the viewer's locale, as the `dateStyle` and
// `timeStyle` of the browser's `Intl.DateTimeFormat` write it.
type DateStyle string

// The values of DateStyle.
const (
	// As in "3/4/26" and "2:30 PM".
	DateStyleShort DateStyle = "short"
	// As in "Mar 4, 2026" and "2:30:00 PM".
	DateStyleMedium DateStyle = "medium"
	// As in "March 4, 2026" and "2:30:00 PM GMT+7".
	DateStyleLong DateStyle = "long"
	// As in "Wednesday, March 4, 2026" and "2:30:00 PM Indochina Time".
	DateStyleFull DateStyle = "full"
)

// DefaultSort is a column a table is sorted by when its query asks for no sort, or the group it is
// grouped by when its query names none, and the direction.
type DefaultSort struct {
	// Column is the name of the column the table is sorted by, or of the group.
	Column string `json:"column"`
	// Descending is whether the sort runs from the highest value down.
	Descending bool `json:"descending"`
}

// DeriveFrom is where a field takes its value from while the user hasn't edited it: another field's
// value, as `using` turns it into this one's.
type DeriveFrom struct {
	// Field is the field whose value this one follows.
	Field string `json:"field"`
	// Using is how the value of `field` becomes this field's.
	Using Derive `json:"using"`
}

// DropdownPlacement is where a dropdown menu opens beside its trigger: on a side, and aligned with
// the trigger's start, center or end, as in `bottom-end`.
type DropdownPlacement string

// The values of DropdownPlacement.
const (
	// Above the trigger, centered.
	DropdownPlacementTop DropdownPlacement = "top"
	// Above the trigger, from its start.
	DropdownPlacementTopStart DropdownPlacement = "top-start"
	// Above the trigger, up to its end.
	DropdownPlacementTopEnd DropdownPlacement = "top-end"
	// Below the trigger, centered.
	DropdownPlacementBottom DropdownPlacement = "bottom"
	// Below the trigger, from its start.
	DropdownPlacementBottomStart DropdownPlacement = "bottom-start"
	// Below the trigger, up to its end.
	DropdownPlacementBottomEnd DropdownPlacement = "bottom-end"
	// Left of the trigger, centered.
	DropdownPlacementLeft DropdownPlacement = "left"
	// Left of the trigger, from its top.
	DropdownPlacementLeftStart DropdownPlacement = "left-start"
	// Left of the trigger, up to its bottom.
	DropdownPlacementLeftEnd DropdownPlacement = "left-end"
	// Right of the trigger, centered.
	DropdownPlacementRight DropdownPlacement = "right"
	// Right of the trigger, from its top.
	DropdownPlacementRightStart DropdownPlacement = "right-start"
	// Right of the trigger, up to its bottom.
	DropdownPlacementRightEnd DropdownPlacement = "right-end"
)

// EmptyStateComponent is a host's component in the place of a table's empty state, by the name that
// its asset module registers it under, as a render hook's component.
type EmptyStateComponent struct {
	// Component is the name that the asset module registers the component under.
	Component string `json:"component"`
	// Props is what the component receives as `props`.
	Props jsontext.Value `json:"props"`
}

// EntryStates is what a record's entries show: their values, and the URLs that those with one link
// to, by entry name. A lazy section of an infolist loads its entries' states as one prop.
type EntryStates struct {
	// IconNodes is the drawings of the icons that the values of the icon entries name.
	IconNodes IconNodes `json:"iconNodes,omitzero"`
	// URLs is the URLs that the entries link to, by entry name.
	URLs map[string]string `json:"urls"`
	// Values is the entries' values, by entry name.
	Values map[string]jsontext.Value `json:"values"`
}

// ExportColumn is a column that an export may write, which the dialog offers as a checkbox.
type ExportColumn struct {
	// Selected is whether the dialog starts with the column checked.
	Selected *bool `json:"selected,omitzero"`
	// Label is the column's header in the file.
	Label string `json:"label"`
	// Name is the column's name, which the request's `columns` lists.
	Name string `json:"name"`
}

// ExportFormat is the ID of a kind of file that an export writes, in kebab case: `csv`, a CSV file,
// and `xlsx`, an Excel workbook, which the renderer names, or a host's or a plugin's own, which
// `formatLabels` names.
type ExportFormat string

// The IDs of the kinds of file that the renderer names.
const (
	// A CSV file.
	ExportFormatCSV ExportFormat = "csv"
	// An Excel workbook.
	ExportFormatXLSX ExportFormat = "xlsx"
)

// Exporter is an export of a list's records, whose dialog chooses its columns and its kind of file.
type Exporter struct {
	// Columns is the columns that the file may have, in its order.
	Columns []ExportColumn `json:"columns"`
	// FormatLabels is the names of the kinds of file that the renderer doesn't name, by ID, as a
	// plugin's `json-lines` is "JSON Lines".
	FormatLabels map[string]string `json:"formatLabels,omitzero"`
	// Formats is the IDs of the kinds of file that the dialog offers, the first chosen until the
	// user picks another: `csv` and `xlsx`, which the renderer names, and a host's or a plugin's
	// own.
	Formats []ExportFormat `json:"formats"`
	// OptionLabels is the labels of the choices that the options' selects start with by their
	// defaults.
	OptionLabels OptionLabels `json:"optionLabels,omitzero"`
	// Options is the components of the options that the dialog asks for under the columns and the
	// kinds of file, whose values the request sends as `options`.
	Options []Component `json:"options,omitzero"`
}

// Expr is a condition on a form's live values, for the `visibleWhen`, `hiddenWhen`, `requiredWhen`
// and `disabledWhen` props of a field. The browser evaluates it as the user edits the form, and the
// server evaluates it again on the submitted values. The values are the ones the form submits, so
// a field that submits nothing, because it is hidden or disabled, reads as `null`, and so does a
// name that is not a field. Every evaluator must agree with the cases in
// conformance/vectors/expr-cases.json.
//
// Its branches share one struct, told apart by op.
type Expr struct {
	Op ExprOp `json:"op"`
	// Field is the name of the field whose value it reads.
	Field *string `json:"field,omitzero"`
	// Value is the value it compares with.
	Value jsontext.Value `json:"value,omitzero"`
	// Values is the values it compares with.
	Values []jsontext.Value `json:"values,omitzero"`
	// Than is what it compares with.
	Than *Operand `json:"than,omitzero"`
	// Count is the number of items that the list must exceed.
	Count *int64 `json:"count,omitzero"`
	// Exprs is the conditions.
	Exprs []Expr `json:"exprs,omitzero"`
	// Expr is the condition.
	Expr *Expr `json:"expr,omitzero"`
}

// FieldBase is the props every built-in field has.
type FieldBase struct {
	// AfterLabel is what the label's row shows after the label, before the hint.
	AfterLabel []FieldSlot `json:"afterLabel,omitzero"`
	// Autofocus is whether the page focuses the field when it opens.
	Autofocus *bool `json:"autofocus,omitzero"`
	// BelowContent is what shows under the input, after the helper text.
	BelowContent []FieldSlot `json:"belowContent,omitzero"`
	// ColumnOrder is where the component sits in its grid's order: before the others below zero, after
	// them above it.
	ColumnOrder *Responsive[int] `json:"columnOrder,omitzero"`
	// ColumnSpan is how many of its grid's columns the component spans, which defaults to what its
	// grid sets.
	ColumnSpan *Responsive[ColumnSpan] `json:"columnSpan,omitzero"`
	// ColumnStart is the column of its grid that the component starts at.
	ColumnStart *Responsive[int] `json:"columnStart,omitzero"`
	// Default is the value the create page starts with.
	Default jsontext.Value `json:"default,omitzero"`
	// DehydratedWhenHidden is whether the field keeps its value while a condition hides it: the form
	// submits it, and the server validates and writes it, as it does a shown field's.
	DehydratedWhenHidden *bool `json:"dehydratedWhenHidden,omitzero"`
	// DeriveFrom fills the field from another field's value as the user types it, until the user edits
	// this one.
	DeriveFrom *DeriveFrom `json:"deriveFrom,omitzero"`
	// Disabled is whether every page shows the field disabled. A disabled field submits nothing, and
	// the server neither validates nor writes it.
	Disabled *bool `json:"disabled,omitzero"`
	// DisabledOn is the pages that show the field disabled, when not all of them do.
	DisabledOn []Operation `json:"disabledOn,omitzero"`
	// DisabledWhen disables the field while the condition holds. A disabled field submits nothing.
	DisabledWhen *Expr `json:"disabledWhen,omitzero"`
	// HelperText is text shown under the input.
	HelperText *string `json:"helperText,omitzero"`
	// HelperTextHTML is HTML shown under the input in place of `helperText`, which the server rendered
	// from Markdown and sanitized.
	HelperTextHTML *string `json:"helperTextHtml,omitzero"`
	// HiddenLabel is whether the label is only read out to screen readers.
	HiddenLabel *bool `json:"hiddenLabel,omitzero"`
	// HiddenOn is the pages that leave the field out.
	HiddenOn []Operation `json:"hiddenOn,omitzero"`
	// HiddenWhen hides the field while the condition holds.
	HiddenWhen *Expr `json:"hiddenWhen,omitzero"`
	// Hint is a short note beside the label.
	Hint *string `json:"hint,omitzero"`
	// HintActions is the actions beside the hint, at the end of the label's row.
	HintActions []FormAction `json:"hintActions,omitzero"`
	// HintColor is the color of the hint and its icon.
	HintColor Color `json:"hintColor,omitzero"`
	// HintHTML is HTML beside the label in place of `hint`, which the server rendered from Markdown
	// and sanitized.
	HintHTML *string `json:"hintHtml,omitzero"`
	// HintIcon is the icon beside the hint.
	HintIcon Icon `json:"hintIcon,omitzero"`
	// HintIconTooltip is the tooltip of the hint's icon, which then shows as a button that the
	// keyboard reaches.
	HintIconTooltip *string `json:"hintIconTooltip,omitzero"`
	// InlineLabel is whether the label sits beside the input rather than above it, from the `sm`
	// container size up.
	InlineLabel *bool `json:"inlineLabel,omitzero"`
	// Label is the label of the input.
	Label string `json:"label"`
	// Live sends the form's state to the server when the field changes, whose `after_state_updated`
	// answers with what it changed in the form.
	Live *LiveField `json:"live,omitzero"`
	// LiveValidation is whether the server validates the field once the user leaves it after changing
	// it, through a Precognition request that names it alone, so its error shows before the form is
	// submitted.
	LiveValidation *bool `json:"liveValidation,omitzero"`
	// Name is the column the field writes, which is also the input's key.
	Name string `json:"name"`
	// Placeholder is text shown in the empty input.
	Placeholder *string `json:"placeholder,omitzero"`
	// PrefixActions is the actions before the input, inside its box.
	PrefixActions []FormAction `json:"prefixActions,omitzero"`
	// ReadOnly is whether the field shows its value without letting the user change it. Like a
	// disabled field, it submits nothing.
	ReadOnly *bool `json:"readOnly,omitzero"`
	// Required is whether both the create and the edit page require a value.
	Required bool `json:"required"`
	// RequiredLocales is the content locales that a translatable field requires a value in, by default
	// the form's first.
	RequiredLocales []string `json:"requiredLocales,omitzero"`
	// RequiredOn is the one page that requires a value, when only one does, such as a password
	// required on create.
	RequiredOn []Operation `json:"requiredOn,omitzero"`
	// RequiredWhen requires a value while the condition holds, on top of `required` and `requiredOn`.
	RequiredWhen *Expr `json:"requiredWhen,omitzero"`
	// SuffixActions is the actions after the input, inside its box.
	SuffixActions []FormAction `json:"suffixActions,omitzero"`
	// Translatable is whether the field's value is a map of the form's content locales to a value each,
	// as `{"en": "Hello", "vi": "Xin chào"}`. The form shows the active locale's, keeps every locale's
	// unsaved input as the user switches, and submits the whole map. Its errors name the locale, as
	// `title.vi`.
	Translatable *bool `json:"translatable,omitzero"`
	// VisibleTo is whether a policy decides who sees the field (`visible_for`): the page then tells no
	// other user about it, such as by the focus that a user shows on it.
	VisibleTo *bool `json:"visibleTo,omitzero"`
	// VisibleWhen shows the field only while the condition holds.
	VisibleWhen *Expr `json:"visibleWhen,omitzero"`
	// WithoutRequiredMark is whether the label leaves out the mark that a required field shows.
	WithoutRequiredMark *bool `json:"withoutRequiredMark,omitzero"`
}

// FieldPatch is what a live field's `after_state_updated` changed in how the page shows one field. A
// key that it left out keeps what the schema and the field's conditions show.
type FieldPatch struct {
	// Disabled is whether the page shows the field disabled.
	Disabled *bool `json:"disabled,omitzero"`
	// Hidden is whether the page hides the field.
	Hidden *bool `json:"hidden,omitzero"`
	// Options is the options that the select offers.
	Options []SelectOption `json:"options,omitzero"`
	// Required is whether the page shows the field required.
	Required *bool `json:"required,omitzero"`
}

// FieldSlot is what a field shows in one of its slots: after its label, or under its input.
//
// Its branches share one struct, told apart by type.
type FieldSlot struct {
	Type FieldSlotType `json:"type"`
	// Color is the color of the text and its icon.
	Color Color `json:"color,omitzero"`
	// HTML is HTML in place of `text`, which the server rendered from Markdown and sanitized.
	HTML *string `json:"html,omitzero"`
	// Icon is the icon before the text.
	Icon Icon `json:"icon,omitzero"`
	// Text is the text.
	Text *string `json:"text,omitzero"`
}

// FilterForm is what a filter's form holds for the value that the query gives it.
type FilterForm struct {
	// OptionLabels is the labels of the records that the form's relationship selects hold, by field.
	OptionLabels OptionLabels `json:"optionLabels"`
	// Values is the values as the form's fields write them, by field: a number for a number field,
	// whose text the query string carries. A field that the query leaves out has none.
	Values map[string]jsontext.Value `json:"values"`
}

// FilterIndicator is a chip above a list that says what a custom filter keeps, which the filter's
// `indicators` give for its value.
type FilterIndicator struct {
	// Field is the field of the filter's form that removing the chip clears.
	Field *string `json:"field,omitzero"`
	// Label is what the chip says.
	Label string `json:"label"`
	// Removable is whether the chip offers to remove what it says: the field it names, or else the
	// whole filter.
	Removable *bool `json:"removable,omitzero"`
}

// FiltersFormComponent is a part of a table's filters form, which lays out the filters it names.
//
// Its branches share one struct, told apart by kind.
type FiltersFormComponent struct {
	Kind FiltersFormComponentKind `json:"kind"`
	// Columns is how many columns the filters take at each size of their container.
	Columns *Responsive[int] `json:"columns,omitzero"`
	// Filters is the names of the filters, in order.
	Filters []string `json:"filters"`
	// Collapsible is whether the heading folds the section away.
	Collapsible *bool `json:"collapsible,omitzero"`
	// Description is the text under the heading.
	Description *string `json:"description,omitzero"`
	// Heading is the section's heading.
	Heading *string `json:"heading,omitzero"`
}

// FiltersFormGrid is a grid of a table's filters.
type FiltersFormGrid struct {
	// Columns is how many columns the filters take at each size of their container.
	Columns Responsive[int] `json:"columns"`
	// Filters is the names of the filters, in order.
	Filters []string `json:"filters"`
}

// FiltersFormSection is a section of a table's filters, under a heading.
type FiltersFormSection struct {
	// Collapsible is whether the heading folds the section away.
	Collapsible *bool `json:"collapsible,omitzero"`
	// Columns is how many columns the filters take at each size of their container, one without it.
	Columns *Responsive[int] `json:"columns,omitzero"`
	// Description is the text under the heading.
	Description *string `json:"description,omitzero"`
	// Filters is the names of the filters, in order.
	Filters []string `json:"filters"`
	// Heading is the section's heading.
	Heading string `json:"heading"`
}

// FiltersLayout is where a table shows its filters, under Filament's names. Where the table's
// container is too narrow for a layout beside or above the records, the layout becomes the Filters
// button, while the active filters' chips stay above the list.
type FiltersLayout string

// The values of FiltersLayout.
const (
	// In a popover behind a Filters button, the default.
	FiltersLayoutDropdown FiltersLayout = "dropdown"
	// In a modal behind a Filters button.
	FiltersLayoutModal FiltersLayout = "modal"
	// Above the table, side by side.
	FiltersLayoutAboveContent FiltersLayout = "aboveContent"
	// Above the table, behind a Filters button that shows and hides them.
	FiltersLayoutAboveContentCollapsible FiltersLayout = "aboveContentCollapsible"
	// Below the table, side by side.
	FiltersLayoutBelowContent FiltersLayout = "belowContent"
	// In a sidebar before the table, at its start.
	FiltersLayoutBeforeContent FiltersLayout = "beforeContent"
	// In a sidebar after the table, at its end.
	FiltersLayoutAfterContent FiltersLayout = "afterContent"
	// In a sidebar before the table, which a Filters button shows and hides.
	FiltersLayoutBeforeContentCollapsible FiltersLayout = "beforeContentCollapsible"
	// In a sidebar after the table, which a Filters button shows and hides.
	FiltersLayoutAfterContentCollapsible FiltersLayout = "afterContentCollapsible"
)

// FontFamily is the font of a [TextColumn]'s text, one of the panel's three.
type FontFamily string

// The values of FontFamily.
const (
	// The panel's sans-serif, the default.
	FontFamilySans FontFamily = "sans"
	// The panel's serif.
	FontFamilySerif FontFamily = "serif"
	// The panel's monospace, as for codes and paths.
	FontFamilyMono FontFamily = "mono"
)

// FontWeight is the weight of a [TextColumn]'s text.
type FontWeight string

// The values of FontWeight.
const (
	// 100.
	FontWeightThin FontWeight = "thin"
	// 200.
	FontWeightExtralight FontWeight = "extralight"
	// 300.
	FontWeightLight FontWeight = "light"
	// 400, the default.
	FontWeightNormal FontWeight = "normal"
	// 500.
	FontWeightMedium FontWeight = "medium"
	// 600.
	FontWeightSemibold FontWeight = "semibold"
	// 700.
	FontWeightBold FontWeight = "bold"
	// 800.
	FontWeightExtrabold FontWeight = "extrabold"
	// 900.
	FontWeightBlack FontWeight = "black"
)

// Form is the create and edit form of a resource.
type Form struct {
	// Columns is the columns that the form lays its components out in, as many of two as its container
	// fits unless it sets them. Each component spans all of them unless it sets its `columnSpan`.
	Columns Responsive[int] `json:"columns"`
	// Components is the form's fields, entries and layouts, in order.
	Components []Component `json:"components"`
	// Locales is the content locales that the form's translatable fields hold a value in, and the one
	// that it shows first. Absent from a form without a translatable field.
	Locales *FormLocales `json:"locales,omitzero"`
	// Locked is whether the record can't be saved as it stands, as a resource's `form_locked` or the
	// form's `disabled_when` decides. The renderer then offers no Save and no save shortcut, since the
	// server refuses the save with a `409`.
	Locked *bool `json:"locked,omitzero"`
	// MaxWidth is how wide the form is at most. Without it, the form fills the page's content width.
	MaxWidth Width `json:"maxWidth,omitzero"`
	// SaveButtons is the buttons beside the form's own save that the user may press, in order, each of
	// which saves the form with some of its fields set.
	SaveButtons []SaveButton `json:"saveButtons,omitzero"`
	// TableOfContents is whether the form lists the headings of its sections that show above them, as
	// links that jump to each one.
	TableOfContents *bool `json:"tableOfContents,omitzero"`
}

// SaveButton is a button that saves a form with some of its fields set, such as Publish. The save is the
// form's own with `_button={name}` in the query.
type SaveButton struct {
	Visibility

	// Label is what the button says.
	Label string `json:"label"`
	// Name is what the save's query calls the button.
	Name string `json:"name"`
	// Values is what the button sets, by field, as the fields submit it.
	Values map[string]jsontext.Value `json:"values"`
}

// FormAction is an action that a form shows beside a field or among its components. Without a
// `transform`, it runs on the server at `{form}/form-actions/{name}` with the form's state as the
// browser holds it and what its modal collected as `input`, and answers with what it changed. With
// one, the browser runs the transform alone, without a request.
type FormAction struct {
	Action

	// Transform is what the action does in the browser alone.
	Transform *FormTransform `json:"transform,omitzero"`
}

// FormLocales is the content locales of a form with translatable fields: each that the switcher offers,
// in the panel's order, and the one that the form shows first. The content locale is apart from the
// interface's language: an editor may write Vietnamese in an English panel.
type FormLocales struct {
	// Active is the locale that the form shows first, one of `available`.
	Active string `json:"active"`
	// Available is the locales that the switcher offers, in the panel's order. The first is the one
	// whose value an expression over a translatable field reads, in the browser and on the server
	// alike.
	Available []ContentLocale `json:"available"`
}

// ContentLocale is a content locale that a form's switcher offers.
type ContentLocale struct {
	// Code is its BCP 47 tag, such as `vi`, under which a translatable field's value holds it.
	Code string `json:"code"`
	// Label is its name in the interface's language, such as "Vietnamese".
	Label string `json:"label"`
}

// FormStatePatch is what a live field's `after_state_updated` changed in its form, which the form
// merges into what the user sees: the values it set, and what it changed in how the page shows each
// field.
type FormStatePatch struct {
	// Fields is what changed in how the page shows each field, by field.
	Fields map[string]FieldPatch `json:"fields,omitzero"`
	// IconNodes is the drawings of the icons that the fields' options name.
	IconNodes IconNodes `json:"iconNodes,omitzero"`
	// Items is the lists that the hook added items to or removed some from, by field, or by the path
	// of an item's list: each names its items in order, by the place that an item had before, or nil
	// for an added one, which starts at its fields' defaults. The paths here, in State and in Fields
	// name an item by its place after.
	Items map[string][]*int `json:"items,omitzero"`
	// State is the values set, by field, as the fields submit them.
	State map[string]jsontext.Value `json:"state,omitzero"`
}

// FormActionResult is what a form action that ran on the server answers: what it changed in the
// form, which the form merges as a live field's patch, and the toast it shows and the page it leads
// to, if any.
type FormActionResult struct {
	FormStatePatch

	// Notification is the toast to show.
	Notification *Notification `json:"notification,omitzero"`
	// Redirect is the page to go to, which the form leaves as an unsaved form is left.
	Redirect *string `json:"redirect,omitzero"`
}

// FormTransform is what an action that runs in the browser alone does with the form's state.
//
// Its branches share one struct, told apart by type.
type FormTransform struct {
	Type FormTransformType `json:"type"`
	// Field is the field whose value the action sets.
	Field string `json:"field"`
	// From is the field whose value the action reads.
	From *string `json:"from,omitzero"`
	// Using is how the value of `from` becomes the field's.
	Using *Derive `json:"using,omitzero"`
}

// IconPosition is where an icon sits beside its label.
type IconPosition string

// The values of IconPosition.
const (
	// Before the label.
	IconPositionBefore IconPosition = "before"
	// After the label.
	IconPositionAfter IconPosition = "after"
)

// ImportColumn is a column that an import writes, which the dialog maps to a column of the file.
type ImportColumn struct {
	// Example is the value that the example CSV file shows for the column.
	Example *string `json:"example,omitzero"`
	// Guesses is more headers that the dialog maps to the column, beside its label and name, ignoring
	// case.
	Guesses []string `json:"guesses,omitzero"`
	// RequiredMapping is whether the import needs a column of the file for it.
	RequiredMapping *bool `json:"requiredMapping,omitzero"`
	// Label is the column's label, which the dialog matches the file's headers with.
	Label string `json:"label"`
	// Name is the record attribute that the column writes, the key of the request's `mapping`.
	Name string `json:"name"`
}

// Importer is an import of a list's records from a CSV file or an Excel workbook, whose dialog maps
// the file's columns to the importer's. `GET {panel}/{resource}/imports/example` downloads a CSV
// file of its columns' labels and examples.
type Importer struct {
	// Columns is the columns that the import writes, in the dialog's order.
	Columns []ImportColumn `json:"columns"`
	// CSVEncoding is the encoding of a CSV file that has no byte order mark and isn't UTF-8, by its
	// name in the WHATWG Encoding Standard in small letters, such as `windows-1258`. Such a file is in
	// `windows-1252` without it.
	CSVEncoding *string `json:"csvEncoding,omitzero"`
	// HeaderOffset is the rows above the header, such as a sheet's title, which the dialog skips as
	// the import does before it reads the header's cells. Blank rows count for nothing.
	HeaderOffset *int64 `json:"headerOffset,omitzero"`
	// MaxRows is the most rows that a file may hold.
	MaxRows int64 `json:"maxRows"`
	// OptionLabels is the labels of the choices that the options' selects start with by their
	// defaults.
	OptionLabels OptionLabels `json:"optionLabels,omitzero"`
	// Options is the components of the options that the dialog asks for under the file's columns.
	// The request sends their values as `options`, a JSON object as text, since its body holds the
	// file.
	Options []Component `json:"options,omitzero"`
}

// Infolist is what the View page shows of a record: entries, and layouts that hold them.
type Infolist struct {
	// Columns is the columns that the infolist lays its components out in. Each spans all of them
	// unless it sets its `columnSpan`.
	Columns Responsive[int] `json:"columns"`
	// Components is the infolist's entries and layouts, in order.
	Components []Component `json:"components"`
	// Locales is the content locales of an infolist with translatable entries, which a switcher
	// above it offers. The page's `?locale=` names the one that the entries show, or else `active`.
	Locales *FormLocales `json:"locales,omitzero"`
}

// InputMode is a text input's `inputMode`.
type InputMode string

// The values of InputMode.
const (
	// Digits and a decimal separator.
	InputModeDecimal InputMode = "decimal"
	// Digits only.
	InputModeNumeric InputMode = "numeric"
	// A telephone keypad.
	InputModeTel InputMode = "tel"
	// A keyboard for URLs.
	InputModeURL InputMode = "url"
)

// Live is how a page refreshes what it shows when records change: by default it offers a refresh,
// and with `auto` it refreshes at once.
type Live struct {
	// Auto is whether the page refreshes at once, rather than offering a refresh.
	Auto *bool `json:"auto,omitzero"`
}

// LiveField is when a live field sends the form's state: as its value changes, unless it waits for
// the user to leave it or to stop typing.
type LiveField struct {
	// Debounce is how many milliseconds it waits after the last change.
	Debounce *int64 `json:"debounce,omitzero"`
	// OnBlur is whether it waits for the user to leave the field.
	OnBlur *bool `json:"onBlur,omitzero"`
}

// Mask is the mask that a text input shows its value through. The value that the form holds and
// sends is the unmasked one, which the server validates.
type Mask struct {
	// Pattern is a fixed shape: 9 takes a digit, a a letter and * either, and any other character is
	// shown where it stands, as the spaces of "9999 9999". The value holds only what was typed in the
	// slots, and must fill every one.
	Pattern *string `json:"pattern,omitzero"`
	// Money is a sum of money in a number column, with fixed separators whatever the page's locale.
	Money *MaskMoney `json:"money,omitzero"`
}

// NavigationBadge is a short text, such as a count, beside a navigation item's label or on the
// corner of an action's trigger. The navigation's badges load after the page, as the optional prop
// `navigationBadges`, keyed by the items' URLs.
type NavigationBadge struct {
	// Color is the badge's color, `primary` when it has none.
	Color Color `json:"color,omitzero"`
	// Label is the badge's text.
	Label string `json:"label"`
	// Tooltip is what the badge counts, which a tooltip shows and assistive technology reads with the
	// item.
	Tooltip *string `json:"tooltip,omitzero"`
}

// Notification is a message shown to the user as a toast, such as "Saved", or kept in their
// notifications.
type Notification struct {
	// Actions is the links under the body, such as "View" for the record that the notification is
	// about.
	Actions []Action `json:"actions,omitzero"`
	// Body is the text under the heading.
	Body *string `json:"body,omitzero"`
	// BodyHTML is the body as HTML, which the server rendered from Markdown and sanitized, instead of
	// `body`.
	BodyHTML *string `json:"bodyHtml,omitzero"`
	// Color is the color that tints the notification's background, which has none unless set.
	Color Color `json:"color,omitzero"`
	// Duration is how long the toast shows, which defaults to the renderer's.
	Duration *NotificationDuration `json:"duration,omitzero"`
	// Icon is the icon beside the title, instead of the status's.
	Icon Icon `json:"icon,omitzero"`
	// IconColor is the icon's color, which defaults to the status's.
	IconColor Color `json:"iconColor,omitzero"`
	// IconNodes is the drawings of the icons that the notification names, when it arrives on its own
	// rather than in a list, which carries its notifications'.
	IconNodes IconNodes `json:"iconNodes,omitzero"`
	// RequestID is the ID of the request that failed on the server, which each line that it wrote to the
	// server's log has.
	RequestID *string `json:"requestId,omitzero"`
	// Status is how the notification shows: its color and icon.
	Status Status `json:"status"`
	// Title is the notification's heading.
	Title string `json:"title"`
}

// NumberFormat is how a [TextColumn] shows a number, with the browser's `Intl.NumberFormat`.
type NumberFormat struct {
	// Compact is whether the number shows in its short form, as in "1.2K" or "₫12M".
	Compact *bool `json:"compact,omitzero"`
	// Currency is the ISO 4217 code of the currency of an amount of money, as in `"EUR"`.
	Currency *string `json:"currency,omitzero"`
	// DecimalPlaces is how many digits follow the decimal separator. It defaults to the locale's, or
	// to the currency's for money.
	DecimalPlaces *int `json:"decimalPlaces,omitzero"`
	// DivideBy is what the value is divided by before it shows, as `100` for an amount stored in
	// cents.
	DivideBy *int64 `json:"divideBy,omitzero"`
	// Locale is the BCP 47 locale that writes the number, as in `"vi-VN"`, rather than the panel's.
	Locale *string `json:"locale,omitzero"`
	// MinorUnits is whether the value counts the minor unit of its currency, as an amount stored in
	// cents, which ISO 4217 gives each currency. It takes no DivideBy.
	MinorUnits *bool `json:"minorUnits,omitzero"`
}

// Operand is what an [Expr] compares a field's value with: a value, `{ "value": 3 }`, or the value
// of another field, `{ "field": "capacity" }`.
type Operand struct {
	// Value is a value, which may be null.
	Value jsontext.Value `json:"value,omitzero"`
	// Field is the name of the field whose value it compares with.
	Field *string `json:"field,omitzero"`
}

// Operation is the page a form is shown on, for props such as `hiddenOn`. The View page shows it
// read-only.
type Operation string

// The values of Operation.
const (
	// The create page.
	OperationCreate Operation = "create"
	// The edit page.
	OperationEdit Operation = "edit"
	// The View page.
	OperationView Operation = "view"
)

// OptionForm is the modal of a [Select]'s option form: the form of the related resource that
// creates a record to choose, or edits the chosen one, as the user may see it, which the field's
// option-form endpoint serves.
type OptionForm struct {
	// DownloadURLs is the signed URLs that download the files of the edited record's `downloadable` fields,
	// under their original names where the field keeps them.
	DownloadURLs FileURLs `json:"downloadUrls"`
	// FileDetails is the files of the form's `openable` file fields, which open over the page.
	// Absent when none is `openable`.
	FileDetails FileDetailsByPath `json:"fileDetails,omitzero"`
	// FileURLs is the URLs of the files that the edited record's file fields hold.
	FileURLs FileURLs `json:"fileUrls"`
	// Form is the form.
	Form Form `json:"form"`
	// Heading is the modal's heading, such as "Create tag".
	Heading string `json:"heading"`
	// IconNodes is the drawings of the icons that the form names.
	IconNodes IconNodes `json:"iconNodes,omitzero"`
	// OptionLabels is the labels of the records that the edited record's relationship fields have
	// chosen.
	OptionLabels OptionLabels `json:"optionLabels"`
	// Record is the record that the form edits, by field, without the fields that the user may not
	// see, or none for a create.
	Record Nullable[map[string]jsontext.Value] `json:"record,omitzero"`
	// RecordKey is the route key of the record that the form edits, which its file fields upload for,
	// or none for a create.
	RecordKey *string `json:"recordKey,omitzero"`
	// Resource is the related resource's slug, which the form's file fields upload for.
	Resource string `json:"resource"`
	// ResourceURL is the related resource's URL, under which the form's own relationship selects
	// search.
	ResourceURL string `json:"resourceUrl"`
}

// OptionLabels is the labels of the records that a record's relationship fields have chosen, by
// field, or for a select in a list's items, by its path, as `sections.story.post_id`, which the
// edit and View pages preload. Those at such a path also name what an item that the user adds to
// the list starts with.
type OptionLabels map[string]OptionLabel

// Page is a page of the panel besides the resources', such as its settings: a form of fields,
// entries and layouts, which it submits when it has a submit handler, and the actions in its
// header.
type Page struct {
	// Form is the page's form, of fields, entries and layouts.
	Form Form `json:"form"`
	// Submit is whether the page submits its form. A page that doesn't shows its form read-only.
	Submit *bool `json:"submit,omitzero"`
	// HeaderActions is the actions in the page's header that the user sees, which run on no record.
	HeaderActions []ActionItem `json:"headerActions,omitzero"`
	// MaxContentWidth is how wide the page's content is at most, or the panel's `maxContentWidth`.
	MaxContentWidth Width `json:"maxContentWidth,omitzero"`
	// Slug is the URL segment of the page, under the panel's path.
	Slug string `json:"slug"`
	// Subheading is the line under the page's heading, when it has one.
	Subheading *string `json:"subheading,omitzero"`
	// SubmitDenial is why the user may not submit the page's form, which shows above the form,
	// read-only and without its submit button, when the page submits but its `authorize_submit` denies
	// the user.
	SubmitDenial *string `json:"submitDenial,omitzero"`
	// SubmitLabel is the label of the form's submit button, which says what submitting does: "Save
	// changes" when the page sets none.
	SubmitLabel *string `json:"submitLabel,omitzero"`
	// Title is the page's heading and title.
	Title string `json:"title"`
	// V is the schema version, 1 in contract v1.
	V Version `json:"v"`
}

// PageComponent is a page of the panel that every renderer provides, which serializes as its
// Inertia component's name, such as `Halogen/Resources/Index`, and has its props type, such as
// `ResourcesIndexProps`. A host's custom page keeps the name it registers, which is none of these.
type PageComponent string

// The values of PageComponent.
const (
	// The login form.
	PageComponentAuthLogin PageComponent = "Halogen/Auth/Login"
	// The form that asks for the email address of the account whose password to reset.
	PageComponentAuthRequestPasswordReset PageComponent = "Halogen/Auth/RequestPasswordReset"
	// The form that sets a new password, which the reset link opens.
	PageComponentAuthResetPassword PageComponent = "Halogen/Auth/ResetPassword"
	// The form where guests sign up.
	PageComponentAuthRegister PageComponent = "Halogen/Auth/Register"
	// The prompt to verify the user's email address.
	PageComponentAuthEmailVerificationPrompt PageComponent = "Halogen/Auth/EmailVerificationPrompt"
	// The second step of a login, which asks for a code or a passkey.
	PageComponentAuthMultiFactorChallenge PageComponent = "Halogen/Auth/MultiFactorChallenge"
	// The page that a user whom the panel requires multi-factor authentication of sets it up on.
	PageComponentAuthSetUpRequiredMultiFactorAuthentication PageComponent = "Halogen/Auth/SetUpRequiredMultiFactorAuthentication"
	// The page where a logged-in user confirms it's them, with their password or their second factor,
	// before an action that requires it.
	PageComponentAuthConfirmPassword PageComponent = "Halogen/Auth/ConfirmPassword"
	// The panel's home page, with its dashboard's widgets.
	PageComponentDashboard PageComponent = "Halogen/Dashboard"
	// The page of a visit that failed, such as to a record that doesn't exist.
	PageComponentError PageComponent = "Halogen/Error"
	// A schema page, such as the panel's settings.
	PageComponentPagesShow PageComponent = "Halogen/Pages/Show"
	// A resource's list.
	PageComponentResourcesIndex PageComponent = "Halogen/Resources/Index"
	// A resource's create page.
	PageComponentResourcesCreate PageComponent = "Halogen/Resources/Create"
	// A record's edit page.
	PageComponentResourcesEdit PageComponent = "Halogen/Resources/Edit"
	// A record's View page.
	PageComponentResourcesView PageComponent = "Halogen/Resources/View"
	// A record's page of its related records, where one of its relation managers shows alone.
	PageComponentResourcesRelated PageComponent = "Halogen/Resources/Related"
	// The panel's activity log, as a table that filters, searches and expands its entries.
	PageComponentActivityIndex PageComponent = "Halogen/Activity/Index"
	// The consent page, where a logged-in user lets an MCP client act as them.
	PageComponentOAuthAuthorize PageComponent = "Halogen/OAuth/Authorize"
	// The screens that the assistant composed and the users saved.
	PageComponentScreensIndex PageComponent = "Halogen/Screens/Index"
	// A screen, a saved one or one of a conversation.
	PageComponentScreensShow PageComponent = "Halogen/Screens/Show"
)

// PageHeading is what a page shows above its content in place of its defaults, each part that is
// set: the title of the browser's tab, the heading, which follows the title unless set, the line
// under the heading, and the page's own breadcrumb, the last.
type PageHeading struct {
	// Breadcrumb is the last breadcrumb, which names the page.
	Breadcrumb *string `json:"breadcrumb,omitzero"`
	// Heading is the page's heading.
	Heading *string `json:"heading,omitzero"`
	// Subheading is the line under the heading.
	Subheading *string `json:"subheading,omitzero"`
	// Title is the title of the browser's tab, and the heading unless the heading is set.
	Title *string `json:"title,omitzero"`
}

// RecordActionState is what an action is on one record, which the page receives per record beside
// the schema. A record that hides an action has no state for it.
type RecordActionState struct {
	// AuthorizationNotification is the policy's denial, which the trigger shows as a danger toast
	// instead of running the action, for an action that the user may not run on the record.
	AuthorizationNotification *string `json:"authorizationNotification,omitzero"`
	// Badge is the badge on the trigger's corner on the record, in place of the action's.
	Badge *NavigationBadge `json:"badge,omitzero"`
	// Color is the trigger's color on the record, in place of the action's.
	Color Color `json:"color,omitzero"`
	// Disabled is whether the record shows the action disabled.
	Disabled *bool `json:"disabled,omitzero"`
	// Icon is the trigger's icon on the record, in place of the action's.
	Icon Icon `json:"icon,omitzero"`
	// Label is the trigger's label on the record, in place of the action's.
	Label *string `json:"label,omitzero"`
	// Optimistic is the values that the record's row shows at once, by column name, as the action
	// runs, until the server answers: what the action writes, for an optimistic action. A refused run
	// puts the row back.
	Optimistic map[string]jsontext.Value `json:"optimistic,omitzero"`
	// Tooltip is why the action is disabled, such as the policy's denial.
	Tooltip *string `json:"tooltip,omitzero"`
	// URL is the page that a URL action opens for the record.
	URL *string `json:"url,omitzero"`
	// Version is the record's version as the page or the row shows it, which the action's run sends in
	// `If-Match`: for an action that requires one, and for the Delete of an Edit page.
	Version *RecordVersion `json:"version,omitzero"`
}

// RecordActionStates is what each record action is on each record of a table's page, by route key,
// then by action name. A record doesn't show an action that it has no state for.
type RecordActionStates map[string]map[string]RecordActionState

// RecordActionsPosition is where a table's row actions show. They stay in view as the other columns
// scroll sideways.
type RecordActionsPosition string

// The values of RecordActionsPosition.
const (
	// In a column after every other, the default.
	RecordActionsPositionAfterColumns RecordActionsPosition = "afterColumns"
	// In a column after the selection's checkboxes and before the others.
	RecordActionsPositionBeforeColumns RecordActionsPosition = "beforeColumns"
	// In a column before every other, the selection's checkboxes included.
	RecordActionsPositionBeforeCells RecordActionsPosition = "beforeCells"
)

// RecordClick is what a click on a table's row does. A table whose rows do nothing is
// `without_record_url`.
type RecordClick string

// The values of RecordClick.
const (
	// Opens the row's URL: the record's edit page, its View page, or the table's `record_url`.
	RecordClickPage RecordClick = "page"
	// Selects the row, or clears its selection.
	RecordClickSelect RecordClick = "select"
	// Expands the row to the table's expansion, or collapses it.
	RecordClickExpand RecordClick = "expand"
	// Opens the record's View page in a modal over the list.
	RecordClickPreview RecordClick = "preview"
)

// RecordModal is what the modal of a simple resource's list starts from: blank, for a create, with
// the labels of the records that its relationship selects start with, or the record that it edits,
// without the fields that the user may not see, with the labels and the files that its fields hold,
// and the form of a locked record, which the modal shows read-only.
type RecordModal struct {
	// DownloadURLs is the signed URLs that download the files of the record's `downloadable` fields,
	// under their original names where the field keeps them.
	DownloadURLs FileURLs `json:"downloadUrls"`
	// FileDetails is the files of the form's `openable` file fields, which open over the page.
	// Absent when none is `openable`.
	FileDetails FileDetailsByPath `json:"fileDetails,omitzero"`
	// FileURLs is the URLs of the files that the record's file fields hold.
	FileURLs FileURLs `json:"fileUrls"`
	// LockedForm is the form of a record that the resource's `form_locked` locks, every field
	// read-only.
	LockedForm *Form `json:"lockedForm,omitzero"`
	// OptionLabels is the labels of the records that the form's relationship fields hold.
	OptionLabels OptionLabels `json:"optionLabels"`
	// Record is the record that the modal edits, or none for a create.
	Record *ResourceRecord `json:"record,omitzero"`
}

// Resource is a model managed by a panel.
type Resource struct {
	// Autosave is how many milliseconds the edit page waits after the user's last change before it
	// saves the form on its own, when the resource autosaves.
	Autosave *int64 `json:"autosave,omitzero"`
	// Breadcrumbs is the pages above the resource's own, which its breadcrumbs start with: the
	// cluster that it joins, the list and the record of a nested resource's parent, and for a lens
	// the resource's list. A nested resource's `slug` is its path under the panel, below its parent
	// record's, such as `meetups/12/agenda-items`.
	Breadcrumbs []Breadcrumb `json:"breadcrumbs,omitzero"`
	// Form is the create and edit form.
	Form Form `json:"form"`
	// FormActionsAreSticky is whether the create and edit pages keep the form's buttons in a bar at
	// the bottom of the window, which says whether the form has unsaved changes.
	FormActionsAreSticky *bool `json:"formActionsAreSticky,omitzero"`
	// IconNodes is the drawings of the icons that the schema names.
	IconNodes IconNodes `json:"iconNodes,omitzero"`
	// Infolist is what the View page shows of a record, when the resource has an infolist, rather than
	// its form read-only.
	Infolist *Infolist `json:"infolist,omitzero"`
	// Lens is the name of the lens whose table the list shows in place of the resource's own, such as
	// `top-writers`: present on the lens's page alone. What the list asks for goes under
	// `{slug}/lenses/{lens}`, and the pages of its records stay under `slug`.
	Lens string `json:"lens,omitzero"`
	// MaxContentWidth is how wide the content of the resource's pages is at most, or the panel's
	// `maxContentWidth`.
	MaxContentWidth Width `json:"maxContentWidth,omitzero"`
	// ModelLabel is what one record is called, such as "blog post".
	ModelLabel string `json:"modelLabel"`
	// NavigationLabel is the label of the resource's link in the sidebar, such as "Blog Posts".
	NavigationLabel string `json:"navigationLabel"`
	// OpenToAI is whether the assistant may read the resource's records, so that its pages offer
	// themselves to a message.
	OpenToAI *bool `json:"openToAi,omitzero"`
	// PluralModelLabel is what the records are called, such as "blog posts".
	PluralModelLabel string `json:"pluralModelLabel"`
	// RecordRouteKeyName is the column whose value identifies a record in the resource's URLs, such as
	// `id` or `slug`.
	RecordRouteKeyName string `json:"recordRouteKeyName"`
	// RecordTitleAttribute is the attribute that names a record in titles and messages, when the
	// resource has one.
	RecordTitleAttribute *string `json:"recordTitleAttribute,omitzero"`
	// Slug is the URL segment of the resource's pages, such as `blog-posts`.
	Slug string `json:"slug"`
	// Table is the list page's table.
	Table Table `json:"table"`
	// V is the schema version, 1 in contract v1.
	V Version `json:"v"`
	// WithoutRecordNavigation is whether a record's pages lead to no previous or next record, so that a
	// link from the list to one leaves out the list's query.
	WithoutRecordNavigation *bool `json:"withoutRecordNavigation,omitzero"`
}

// SearchMode is how a table's search matches the searchable columns (D41).
type SearchMode string

// The values of SearchMode.
const (
	// Each word of the search is contained in one of the columns, as a `like` that no index can help
	// finds it.
	SearchModeContains SearchMode = "contains"
	// As `Contains`, through the trigram indexes of PostgreSQL's `pg_trgm` on the text columns.
	SearchModeTrigram SearchMode = "trigram"
	// The search's words in the full-text index of the text columns, the most relevant records first.
	SearchModeFullText SearchMode = "fullText"
	// The keys that the model's search engine finds, of which the list shows those that it holds, up
	// to the engine's limit: the totals are approximate.
	SearchModeEngine SearchMode = "engine"
)

// SelectOption is one option of a [Select]. The value is the text the browser sends for it.
type SelectOption struct {
	// Description is a line under the label that says more of the option.
	Description *string `json:"description,omitzero"`
	// Icon is the icon before the label.
	Icon Icon `json:"icon,omitzero"`
	// Image is the URL of the image before the label, such as a person's avatar.
	Image *string `json:"image,omitzero"`
	// Label is the option's text.
	Label string `json:"label"`
	// Parent is the value of the option that this one sits under: in a tree, its parent's, or none
	// at the tree's root, and among the option labels of a list's items, the type of a polymorphic
	// relationship's record, since records of two types may share a key.
	Parent *string `json:"parent,omitzero"`
	// Props is what the option carries for a component of the host's own, such as a file's dimensions.
	// It marshals to JSON, for any user who finds the option to read. No renderer draws it.
	Props any `json:"props,omitzero"`
	// Value is the value that the field submits.
	Value string `json:"value"`
}

// SelectTable is the table that a [Select] with `tableSelect` opens in a modal: the related
// resource's schema, as the user may see it, and a page of the records that the select offers, which
// the field's table endpoint serves for the table's query.
type SelectTable struct {
	// Options is the option of each record of the page, in the page's order: the value that choosing the
	// record writes, and how the select shows it.
	Options []SelectOption `json:"options"`
	// Query is the table's search, sort, filters, tab and page.
	Query TableQuery `json:"query"`
	// RecordIconNodes is the drawings of the icons that the records' cells name, from the closures of the
	// columns.
	RecordIconNodes IconNodes `json:"recordIconNodes,omitzero"`
	// Records is the page of records that the table's query asks for.
	Records Records `json:"records"`
	// Resource is the related resource, without its form, its infolist and its actions.
	Resource Resource `json:"resource"`
}

// Status is how a [Notification] is shown: its color and icon.
type Status string

// The values of Status.
const (
	// Something went well.
	StatusSuccess Status = "success"
	// Something needs care.
	StatusWarning Status = "warning"
	// Something failed.
	StatusDanger Status = "danger"
	// Something to know.
	StatusInfo Status = "info"
)

// Board is a layout that groups a table's records into the columns of a board, by the value of a
// column. A move of a card writes the column through
// `PATCH {panel}/{resource}/{key}/columns/{column}`, as a select column's cell does, and the page's
// BoardColumns counts the records of each column.
type Board struct {
	// Column is the model's column that a move writes, whose value each record carries.
	Column string `json:"column"`
	// Columns is the columns of a board by an enum, in order. A board by a relation has none: its
	// columns are related records, which the page's BoardColumns labels.
	Columns []BoardColumn `json:"columns,omitzero"`
}

// BoardColumn is a column of a board: a value of the board's column.
type BoardColumn struct {
	// Color is the value's color.
	Color Color `json:"color,omitzero"`
	// Icon is the value's icon.
	Icon Icon `json:"icon,omitzero"`
	// Label is the value's label.
	Label string `json:"label"`
	// Value is the value, as text.
	Value string `json:"value"`
}

// Calendar is a layout that shows a table's records on a calendar, from the moment that a column of
// theirs holds. A record that the user moves writes its columns through
// `PATCH {panel}/{resource}/{key}/columns/{start}`, with its new end beside the `value`, and one that
// they resize through `PATCH {panel}/{resource}/{key}/columns/{end}`.
type Calendar struct {
	// Color is the color of the records on the days, primary unless set.
	Color Color `json:"color,omitzero"`
	// DefaultView is the view that opens when the query names none, the month unless set.
	DefaultView CalendarView `json:"defaultView,omitzero"`
	// End is the model's column that holds when a record ends, which may be null: the moment itself,
	// or the last day for a column of dates.
	End string `json:"end,omitzero"`
	// Start is the model's column that holds when a record starts, whose value each record carries.
	Start string `json:"start"`
	// Title is the model's column that names a record, in place of the resource's record title.
	Title string `json:"title,omitzero"`
	// WithoutMoves is whether the records keep their place.
	WithoutMoves *bool `json:"withoutMoves,omitzero"`
	// WithoutTime is whether the columns hold dates, which take whole days.
	WithoutTime *bool `json:"withoutTime,omitzero"`
	// WithoutTimezone is whether the columns hold wall times, which no time zone shifts.
	WithoutTimezone *bool `json:"withoutTimezone,omitzero"`
}

// Planner is a layout that shows a table's records in a row for each related record, over the hours of
// a day or the days of a week or a month. A record that the user moves writes its columns through
// `PATCH {panel}/{resource}/{key}/columns/{start}`, with its new end beside the `value`, and the key
// of its new row, or null for the row without one, as the `row` when that changes. One that they
// resize goes through `PATCH {panel}/{resource}/{key}/columns/{end}`. The page's PlannerRows holds the
// rows.
type Planner struct {
	// Color is the color of the records in the rows, primary unless set.
	Color Color `json:"color,omitzero"`
	// DefaultView is the view that opens when the query names none: unless set, the day, or the week
	// for columns of dates, which have no day.
	DefaultView PlannerView `json:"defaultView,omitzero"`
	// End is the model's column that holds when a record ends, which may be null: the moment itself,
	// or the last day for a column of dates.
	End string `json:"end,omitzero"`
	// Hours is the hours that the day shows, which widen for a record outside them: the whole day
	// unless set.
	Hours *PlannerHours `json:"hours,omitzero"`
	// Row is the model's column that holds the key of the related record whose row a record is in,
	// whose value each record carries.
	Row string `json:"row"`
	// Start is the model's column that holds when a record starts, whose value each record carries.
	Start string `json:"start"`
	// Title is the model's column that names a record, in place of the resource's record title.
	Title string `json:"title,omitzero"`
	// WithoutMoves is whether the records keep their place.
	WithoutMoves *bool `json:"withoutMoves,omitzero"`
	// WithoutTime is whether the columns hold dates, which take whole days.
	WithoutTime *bool `json:"withoutTime,omitzero"`
	// WithoutTimezone is whether the columns hold wall times, which no time zone shifts.
	WithoutTimezone *bool `json:"withoutTimezone,omitzero"`
}

// PlannerHours is the hours of a day that a planner shows.
type PlannerHours struct {
	// From is the time of the day that they start at, as in `08:00`.
	From string `json:"from"`
	// Until is the time of the day that they end at, as in `18:00`, or `24:00` for the end of the day.
	Until string `json:"until"`
}

// Table is the list page of a resource.
type Table struct {
	// AllPaginationPageOption is whether the per-page selector offers "All", the page size of
	// `maxSelectableRecords`, which `paginationPageOptions` then holds.
	AllPaginationPageOption *bool `json:"allPaginationPageOption,omitzero"`
	// Board is the board that the list offers beside its rows, which `?layout=board` shows.
	Board *Board `json:"board,omitzero"`
	// Calendar is the calendar that the list offers beside its rows, which `?layout=calendar` shows.
	Calendar *Calendar `json:"calendar,omitzero"`
	// ClientSide is whether the browser sorts and searches the records, which the list receives all at
	// once, up to `maxSelectableRecords`, while its filters and tabs still ask the server. The browser
	// sums up the records that its search leaves: all of them when the list holds every match, else
	// its own.
	ClientSide *bool `json:"clientSide,omitzero"`
	// ColumnBorders is whether lines part the columns as they part the rows.
	ColumnBorders *bool `json:"columnBorders,omitzero"`
	// ColumnGroups is the headings over groups of the columns.
	ColumnGroups []ColumnGroup `json:"columnGroups,omitzero"`
	// Columns is the columns, in order.
	Columns []Column `json:"columns"`
	// ColumnsLayout is how each record lays its columns out as a card, rather than as a row of cells,
	// on every screen. The table then has no header, and sorts through a select.
	ColumnsLayout []ColumnLayout `json:"columnsLayout,omitzero"`
	// ContentGrid is how many cards of the columns layout show side by side at each size of their
	// container, one without it.
	ContentGrid *Responsive[int] `json:"contentGrid,omitzero"`
	// CountLimit is the most records that the list counts: past it, the total reads as this many and
	// more, and the list has no last page.
	CountLimit *int64 `json:"countLimit,omitzero"`
	// CreateAnother is whether the create page offers "Create and add another".
	CreateAnother *bool `json:"createAnother,omitzero"`
	// DefaultGroup is the group of a list whose query names none.
	DefaultGroup *DefaultSort `json:"defaultGroup,omitzero"`
	// DefaultPaginationPageOption is the page size of a request that asks for none, or for one that
	// isn't offered.
	DefaultPaginationPageOption int64 `json:"defaultPaginationPageOption"`
	// DefaultSort is the sort of a list whose query asks for none.
	DefaultSort *DefaultSort `json:"defaultSort,omitzero"`
	// DefaultSortThen is the levels of the default sort after `defaultSort`, which order the records
	// that it orders alike, in turn.
	DefaultSortThen []DefaultSort `json:"defaultSortThen,omitzero"`
	// DefaultTab is the tab that is open until the user opens another, rather than the first.
	DefaultTab *string `json:"defaultTab,omitzero"`
	// DeferFilters is whether the filters wait for an Apply button rather than filtering the list as
	// each changes. Without it, the filters of a popover, a modal and a sheet wait, and those beside
	// the list don't.
	DeferFilters *bool `json:"deferFilters,omitzero"`
	// Density is how dense the rows are until the viewer chooses, compact without one.
	Density TableDensity `json:"density,omitzero"`
	// Description is the text under the table's heading.
	Description *string `json:"description,omitzero"`
	// EmptyStateActions is the names of the list page's header actions that the empty state offers.
	EmptyStateActions []string `json:"emptyStateActions,omitzero"`
	// EmptyStateComponent is a host's component in the place of the empty state.
	EmptyStateComponent *EmptyStateComponent `json:"emptyStateComponent,omitzero"`
	// EmptyStateDescription is the text under the empty state's heading.
	EmptyStateDescription *string `json:"emptyStateDescription,omitzero"`
	// EmptyStateHeading is what the list says when it has no records at all, rather than none that
	// match.
	EmptyStateHeading *string `json:"emptyStateHeading,omitzero"`
	// EmptyStateIcon is the icon of the empty state.
	EmptyStateIcon Icon `json:"emptyStateIcon,omitzero"`
	// ExpandSingle is whether expanding a row collapses the one expanded before.
	ExpandSingle *bool `json:"expandSingle,omitzero"`
	// Expansion is what an expanded row shows of its record, whose entries load as the row expands.
	Expansion *Infolist `json:"expansion,omitzero"`
	// Exporter is the export of the list's records, or of the selected ones, which the built-in
	// `export` action's dialog chooses the columns and the kind of file of. Nil for a user who may
	// not export, and where the resource doesn't place the action.
	Exporter *Exporter `json:"exporter,omitzero"`
	// ExtremePaginationLinks is whether the pages' links lead to the first and the last page as well.
	ExtremePaginationLinks *bool `json:"extremePaginationLinks,omitzero"`
	// Filters is the filters, read from `filter[name]=value`.
	Filters []Filter `json:"filters"`
	// FiltersFormColumns is how many columns of equal width the filters take at each size of their
	// container, each with its label above its control. Unless the table sets them, as many of four
	// columns as keep 14rem each: one in a popover, a sheet or an aside, and up to four above a wide
	// table.
	FiltersFormColumns Responsive[int] `json:"filtersFormColumns"`
	// FiltersFormMaxHeight is how tall the filters' popover or modal grows before it scrolls, a CSS
	// length such as `32rem`.
	FiltersFormMaxHeight *string `json:"filtersFormMaxHeight,omitzero"`
	// FiltersFormSchema is how the filters form lays the filters out in grids and sections, by name.
	// The filters that no part names follow them, in the form's own columns.
	FiltersFormSchema []FiltersFormComponent `json:"filtersFormSchema,omitzero"`
	// FiltersFormWidth is how wide the filters' popover or modal is at most, set on every table:
	// unless the table sets a width, `sm` for a popover and `lg` for a modal. The filters' columns
	// follow the width it leaves them.
	FiltersFormWidth Width `json:"filtersFormWidth,omitzero"`
	// FiltersLayout is where the filters show: behind a Filters button that counts the active ones and
	// opens a popover, a bottom sheet on a phone, unless the table sets another layout.
	FiltersLayout FiltersLayout `json:"filtersLayout"`
	// Groups is the groups that the user may group the records by, `group=name`, each of which keeps
	// its records together under a row of its own.
	Groups []TableGroup `json:"groups,omitzero"`
	// HeaderActions is the actions in the table's header, such as create.
	HeaderActions []ActionItem `json:"headerActions"`
	// Heading is the heading above the table.
	Heading *string `json:"heading,omitzero"`
	// Importer is the import that writes the list's records from a CSV file, which the built-in
	// `import` action opens wherever the resource places it. Nil for a user who may not import,
	// and where the resource doesn't place the action.
	Importer *Importer `json:"importer,omitzero"`
	// InfiniteScroll is whether the list pages by cursor and loads the next page as its end scrolls
	// into view, the records of each joining those above them.
	InfiniteScroll *bool `json:"infiniteScroll,omitzero"`
	// LazyLoaded is whether the list loads its records after its page, which paints the table's
	// frame and placeholders of its rows at once, for a table whose query is slow.
	LazyLoaded *bool `json:"lazyLoaded,omitzero"`
	// Live refreshes the records as they change.
	Live *Live `json:"live,omitzero"`
	// Locales is the content locales of a table with translatable columns, which a switcher above
	// it offers. The query's `locale` names the one that the columns show.
	Locales *FormLocales `json:"locales,omitzero"`
	// MaxSelectableRecords is the most records that a bulk action runs on during the request. The list
	// offers to select every matching record only when one of its bulk actions runs on that many.
	MaxSelectableRecords int64 `json:"maxSelectableRecords"`
	// PaginationPageOptions is the page sizes that the per-page selector offers, the only ones a
	// request may ask for.
	PaginationPageOptions []int64 `json:"paginationPageOptions"`
	// Planner is the planner that the list offers beside its rows, which `?layout=planner` shows.
	Planner *Planner `json:"planner,omitzero"`
	// PollingInterval is how often the list reloads its records, in milliseconds.
	PollingInterval *int64 `json:"pollingInterval,omitzero"`
	// PollingToggle is whether the list offers its viewer to pause and resume the polling, which the
	// browser keeps per user.
	PollingToggle *bool `json:"pollingToggle,omitzero"`
	// ReadOnly is whether the table is read-only for the user: it offers no actions, and the server
	// refuses a run of one.
	ReadOnly *bool `json:"readOnly,omitzero"`
	// RecordActions is the actions on each row.
	RecordActions []ActionItem `json:"recordActions"`
	// RecordActionsPosition is where the row actions show, after the other columns without one.
	RecordActionsPosition RecordActionsPosition `json:"recordActionsPosition,omitzero"`
	// RecordClick is what a click on a row does: it opens the row's URL without one.
	RecordClick RecordClick `json:"recordClick,omitzero"`
	// Reorderable is whether the user may put the records in order, which the list sends to
	// `POST {panel}/{resource}/reorderings` as `keys`, the route keys of every record in their new
	// order, and `key`, that of the one that the user moved. In a Tree it sends that one alone, as
	// `key`, `parent`, null for the top, and `before`, the sibling that it goes before, null for the
	// last place, beside the record's `version` when the page has it.
	Reorderable *bool `json:"reorderable,omitzero"`
	// SearchDebounce is how long the search input waits after the last keystroke before it searches,
	// in milliseconds: 500 without one.
	SearchDebounce *int64 `json:"searchDebounce,omitzero"`
	// SearchLabels is the labels that the search input's default placeholder names, in order, when
	// they aren't those of the columns marked `searchable`: the table also searches model columns that
	// no column shows, or, empty, it searches through a method of the resource's.
	SearchLabels []string `json:"searchLabels,omitzero"`
	// SearchMode is how the search matches the searchable columns, when not by the text that they
	// contain. It stays on the server.
	SearchMode SearchMode `json:"-"`
	// SearchOnBlur is whether the search input searches only as it loses the focus or the user presses
	// Enter, rather than as the user types.
	SearchOnBlur *bool `json:"searchOnBlur,omitzero"`
	// SearchPlaceholder is the search input's placeholder, in the place of the default that names the
	// searched columns.
	SearchPlaceholder *string `json:"searchPlaceholder,omitzero"`
	// Searchable is whether the table can be searched: it has a column to search in. Otherwise the
	// page shows no search input.
	Searchable *bool `json:"searchable,omitzero"`
	// SelectCurrentPageOnly is whether the list leaves out the offer to select every matching record.
	SelectCurrentPageOnly *bool `json:"selectCurrentPageOnly,omitzero"`
	// Selectable is whether the rows can be selected without a bulk action that allows them, for the
	// record actions that read the selection.
	Selectable *bool `json:"selectable,omitzero"`
	// Striped is whether every other row is tinted, which helps the eye follow a wide row.
	Striped *bool `json:"striped,omitzero"`
	// Tabs is the tabs above the list, each of which keeps the records it matches. The `tab` query
	// string names the open one, and the first is open without it.
	Tabs []TableTab `json:"tabs,omitzero"`
	// ToolbarActions is the actions on the selected rows, above the table.
	ToolbarActions []ActionItem `json:"toolbarActions"`
	// Tree shows each record under its parent, a record of the same list, while the list is in its own
	// order with no search, filter or tab, as the page's RecordParents then tells.
	Tree *TableTree `json:"tree,omitzero"`
	// WithoutPagination is whether the list shows its records on one page, of up to
	// `maxSelectableRecords`, with no page sizes, and previous and next only when more records match.
	WithoutPagination *bool `json:"withoutPagination,omitzero"`
	// WithoutQueryPersistence is whether the browser forgets the list's search, filters, sort and page
	// once the user leaves it, rather than returning to them.
	WithoutQueryPersistence *bool `json:"withoutQueryPersistence,omitzero"`
	// WithoutSavedViews is whether the list offers no Views menu, though the panel keeps saved views.
	// It stays on the server, whose `savedViews` prop is null.
	WithoutSavedViews *bool `json:"-"`
	// WithoutStackedOnMobile is whether a phone shows the table's rows as rows of cells, which scroll
	// sideways, rather than as cards of label and value pairs.
	WithoutStackedOnMobile *bool `json:"withoutStackedOnMobile,omitzero"`
}

// TableGroup is a group that a table's records may be grouped by: its records follow each other, in
// the group's order, under a row that names their group.
type TableGroup struct {
	// Collapsed is whether each collapsible group starts collapsed.
	Collapsed *bool `json:"collapsed,omitzero"`
	// Collapsible is whether each group's row collapses and expands its records.
	Collapsible *bool `json:"collapsible,omitzero"`
	// Date is whether the groups are days, whose titles are ISO 8601 dates that the renderer shows in
	// the panel's locale.
	Date *bool `json:"date,omitzero"`
	// Descending is whether choosing the group orders the groups from the highest value down, as the
	// days of a queue newest first.
	Descending *bool `json:"descending,omitzero"`
	// Label is the group's text in the list's grouping control, as in "Stage".
	Label string `json:"label"`
	// Name is the group's value in the `group` query string.
	Name string `json:"name"`
}

// TableTab is a tab above a list, which keeps the records that its filters match.
type TableTab struct {
	// BadgeColor is the color of the tab's badge, gray without one.
	BadgeColor Color `json:"badgeColor,omitzero"`
	// BadgeCount is whether the tab shows how many records it keeps, which the list page's `tabCounts`
	// holds.
	BadgeCount *bool `json:"badgeCount,omitzero"`
	// Icon is the icon before the tab's text.
	Icon Icon `json:"icon,omitzero"`
	// Label is the tab's text.
	Label string `json:"label"`
	// Name is the tab's value in the `tab` query string.
	Name string `json:"name"`
}

// TableTree is a table whose records nest under one another, by a column that holds the key of each
// record's parent.
type TableTree struct {
	// MaxDepth is the most levels that a move may make, counted from 1 for the records without a
	// parent. Records that are deeper already still show.
	MaxDepth *int64 `json:"maxDepth,omitzero"`
}

// TableWidgetData is the data of a `TableWidget`, and of a `CalendarWidget` or a `PlannerWidget`, whose
// Query lays the records out on the table's calendar or planner: its resource's schema and a page of
// its records, as a relation manager's tab receives them, with the record actions that the widget
// offers, whether the table has a pager, and its columns' summaries.
type TableWidgetData struct {
	// Can is what the user may do to each record of the page.
	Can RecordAbilities `json:"can"`
	// ListURL is the resource's list, without a query, which **Open the list** leads to with the table's
	// own. Absent when the list can't show the same records: for a nested resource, for a widget that
	// narrows its query, and for a table apart from a resource.
	ListURL *string `json:"listUrl,omitzero"`
	// Paginated is whether the table pages its records, rather than showing the first of them alone.
	Paginated bool `json:"paginated"`
	// PlannerRows is the rows of the planner that a `PlannerWidget` shows, in order.
	PlannerRows []PlannerRow `json:"plannerRows,omitzero"`
	// Query is the table's search, sort, filters, tab and page.
	Query TableQuery `json:"query"`
	// RecordActions is what each record action is on each record of the page, when the widget offers
	// them.
	RecordActions RecordActionStates `json:"recordActions"`
	// RecordIconNodes is the drawings of the icons that the records' cells and record actions name, from
	// the closures of the columns and the actions.
	RecordIconNodes IconNodes `json:"recordIconNodes,omitzero"`
	// RecordURLs is where the rows lead that don't lead to `{resource}/{key}/edit`, or to the View
	// page: where the table's `record_url` says, to the list that opens a simple resource's modal, or
	// nowhere for a nested resource's.
	RecordURLs RecordURLs `json:"recordUrls,omitzero"`
	// Records is the page of records that the widget's query asks for.
	Records Records `json:"records"`
	// Resource is the resource, as the user may see it, with the columns that the widget shows.
	Resource Resource `json:"resource"`
	// Summaries is the summaries of the columns that summarize their values, when any of those that the
	// widget shows does: over the records that the widget's query, search, filters and tab keep, and over
	// the page's when they take several pages.
	Summaries *TableSummaries `json:"summaries,omitzero"`
}

// TextColumn is a column that shows its value as text, or as a badge, a number in the viewer's
// locale and a timestamp as a date. A list shows its items, separated by commas or one per line.
type TextColumn struct {
	ColumnBase
	TextFormat

	// Action is the name of the record action that a click on the cell runs, when the record offers
	// it.
	Action *string `json:"action,omitzero"`
	// Default is the value shown for a missing value, formatted as any other.
	Default jsontext.Value `json:"default,omitzero"`
	// Description is the record's attribute shown, smaller, below the value.
	Description *string `json:"description,omitzero"`
	// Icons is the icons of the values, which win over Icon: in the value's badge, or before a single
	// value shown as text.
	Icons []ValueIcon `json:"icons,omitzero"`
	// Lazy is whether the value is one that the server computes apart from the record, which the cell
	// shows a placeholder for until the page's LazyStates holds it.
	Lazy *bool `json:"lazy,omitzero"`
	// OpenURLInNewTab is whether the URL that a row carries for the cell opens in a new tab.
	OpenURLInNewTab *bool `json:"openUrlInNewTab,omitzero"`
	// Placeholder is the text shown, muted, for a missing value.
	Placeholder *string `json:"placeholder,omitzero"`
	// Summarizers is the summaries of the column that the table's footer and its group rows show, in
	// order.
	Summarizers []Summarizer `json:"summarizers,omitzero"`
	// Tooltip is text shown on hover or focus of a cell.
	Tooltip *string `json:"tooltip,omitzero"`
	// WithoutClick is whether a click on the cell does nothing, rather than what a click on its row
	// does.
	WithoutClick *bool `json:"withoutClick,omitzero"`
}

// Summarizer is a summary of a TextColumn's or an IconColumn's values, whose value a list's
// summaries carry under its Kind, for the page, for all the matching records and for each group.
type Summarizer struct {
	// Icons is whether a `count` of an `IconColumn` counts the records of each value that the column
	// draws an icon for, which the summary's `icons` carries.
	Icons *bool `json:"icons,omitzero"`
	// Kind is what the summary computes, which also names its value.
	Kind SummaryKind `json:"kind"`
	// Label is what the summary's value is headed by, rather than the kind's own word. A `custom`
	// summary always has one.
	Label *string `json:"label,omitzero"`
	// Locale is the BCP 47 locale that writes the summary's value, as in "vi-VN", rather than the
	// column's or the panel's.
	Locale *string `json:"locale,omitzero"`
	// Name is the name of a `custom` summary, under which a list's summaries carry its value in
	// `custom`.
	Name *string `json:"name,omitzero"`
	// Plain is whether a `custom` summary's value is text, which shows as it is, rather than a number
	// or a moment, which shows as the column writes its values.
	Plain *bool `json:"plain,omitzero"`
}

// SummaryKind is what a Summarizer computes over the values of its column.
type SummaryKind string

// The values of SummaryKind.
const (
	// The sum of the values.
	SummaryKindSum SummaryKind = "sum"
	// The average of the values that aren't empty.
	SummaryKindAverage SummaryKind = "average"
	// How many records have a value.
	SummaryKindCount SummaryKind = "count"
	// The smallest and the largest value.
	SummaryKindRange SummaryKind = "range"
	// A typed aggregate of the records that the host declares, which its `name` tells apart.
	SummaryKindCustom SummaryKind = "custom"
)

// TextInput is a single-line input of text or a number. A number input's value is a JSON number, or
// `null` for an empty input.
type TextInput struct {
	FieldBase

	// Autocapitalize is how a phone's keyboard capitalizes what is typed.
	Autocapitalize Autocapitalize `json:"autocapitalize,omitzero"`
	// Autocomplete is what the browser may fill the input with, an `autocomplete` token such as
	// `username` or `current-password`. A password defaults to `new-password`.
	Autocomplete Autocomplete `json:"autocomplete,omitzero"`
	// Copyable is whether a button beside the input copies its value to the clipboard.
	Copyable *bool `json:"copyable,omitzero"`
	// Currency is the ISO 4217 code of the currency of a money input, as in `"VND"`. The input reads
	// and groups the amount in the page's formatting locale, with the currency's decimal places, shows
	// the currency's symbol where the locale writes it, and keeps a JSON number.
	Currency *string `json:"currency,omitzero"`
	// Datalist is values that the browser suggests as the user types, from which they may still
	// differ.
	Datalist []string `json:"datalist,omitzero"`
	// InputMode is the keyboard that the browser shows. A number input whose mode is `numeric` steps
	// by 1.
	InputMode InputMode `json:"inputMode,omitzero"`
	// Mask is the mask that the input shows its value through, which the value itself doesn't hold.
	Mask *Mask `json:"mask,omitzero"`
	// MaxLength is the most characters the value may have.
	MaxLength *int64 `json:"maxLength,omitzero"`
	// MaxValue is the largest number a number input takes.
	MaxValue *float64 `json:"maxValue,omitzero"`
	// MergeTags is the merge tags that a menu beside the input inserts at the caret. The value holds a
	// tag as the text `{{ name }}`, which the application fills, and a value with a tag that isn't
	// listed is invalid.
	MergeTags []MergeTag `json:"mergeTags,omitzero"`
	// MinLength is the fewest characters the value may have.
	MinLength *int64 `json:"minLength,omitzero"`
	// MinValue is the smallest number a number input takes.
	MinValue *float64 `json:"minValue,omitzero"`
	// MinorUnits is whether the value counts the minor unit of its `currency`, as an amount stored in
	// cents. The input shows and reads the amount itself, with the digits that ISO 4217 gives that
	// currency, so `1999` is 19.99 for `USD`, 1,999 for `JPY` and 1.999 for `KWD`, and rounds what is
	// typed to a whole minor unit. `minValue`, `maxValue`, `step` and `default` count the minor unit
	// too. Without a `step`, the arrows step by one of the currency.
	MinorUnits *bool `json:"minorUnits,omitzero"`
	// Nullable is whether the column takes `null`, which the renderer sends for an empty input.
	Nullable *bool `json:"nullable,omitzero"`
	// Pattern is a regex that the whole value must match, as the input's `pattern` checks it.
	Pattern *string `json:"pattern,omitzero"`
	// Prefix is text shown before the input, such as a URL's start.
	Prefix *string `json:"prefix,omitzero"`
	// PrefixIcon is an icon shown before the input, after the prefix.
	PrefixIcon Icon `json:"prefixIcon,omitzero"`
	// Revealable is whether a button shows and hides a password as typed.
	Revealable *bool `json:"revealable,omitzero"`
	// Step is the interval a number input's arrows step by. Without it, an integer steps by 1 and a
	// decimal takes any value.
	Step *float64 `json:"step,omitzero"`
	// Suffix is text shown after the input, such as a unit.
	Suffix *string `json:"suffix,omitzero"`
	// SuffixIcon is an icon shown after the input, before the suffix.
	SuffixIcon Icon `json:"suffixIcon,omitzero"`
	// Type is the input's `type`. It defaults to `text`.
	Type TextInputType `json:"type,omitzero"`
}

// TextInputType is a text input's `type`, when it isn't `text`.
type TextInputType string

// The values of TextInputType.
const (
	// An email address, which the browser checks and offers a keyboard for.
	TextInputTypeEmail TextInputType = "email"
	// A number, which the form submits as a JSON number.
	TextInputTypeNumber TextInputType = "number"
	// A password, whose characters the input hides.
	TextInputTypePassword TextInputType = "password"
)

// TextSize is the size of a [TextColumn]'s text.
type TextSize string

// The values of TextSize.
const (
	// Extra small, as a caption.
	TextSizeXS TextSize = "xs"
	// Small, the table's own.
	TextSizeSM TextSize = "sm"
	// Medium, as body text.
	TextSizeMD TextSize = "md"
	// Large, as a heading.
	TextSizeLG TextSize = "lg"
)

// ValueColor is the color of the cells whose value is `value`, the column's value as the record
// carries it.
type ValueColor struct {
	// Color is the color of the cells with the value.
	Color Color `json:"color"`
	// Value is the value, as the record carries it.
	Value jsontext.Value `json:"value"`
}

// ValueLabel is the text shown for the cells whose value is `value`, the column's value as the
// record carries it.
type ValueLabel struct {
	// Label is the text shown for the value.
	Label string `json:"label"`
	// Value is the value, as the record carries it.
	Value jsontext.Value `json:"value"`
}

// VerticalAlignment is where a cell's content sits within the height of its row.
type VerticalAlignment string

// The values of VerticalAlignment.
const (
	// At the top of the row.
	VerticalAlignmentStart VerticalAlignment = "start"
	// In the middle of the row, the default.
	VerticalAlignmentCenter VerticalAlignment = "center"
	// At the bottom of the row.
	VerticalAlignmentEnd VerticalAlignment = "end"
)

// Widget is a widget of the dashboard, or of the header or footer of a resource's page. Its data is
// the page prop `widget:{name}`, which loads right after the page, in a group of its own, unless
// the widget is eager.
type Widget struct {
	// ColumnSpan is how many of the page's widget columns it spans, one unless set.
	ColumnSpan *Responsive[ColumnSpan] `json:"columnSpan,omitzero"`
	// Component is the component that renders it: `StatsOverviewWidget`, `ChartWidget`, `TableWidget`,
	// or the name that the host's asset module registers a custom widget under.
	Component string `json:"component"`
	// Description is the text under the heading.
	Description *string `json:"description,omitzero"`
	// Eager is whether its data comes with the page rather than right after it.
	Eager *bool `json:"eager,omitzero"`
	// Heading is the widget's heading.
	Heading *string `json:"heading,omitzero"`
	// Name is the widget's key, which names its page prop `widget:{name}`.
	Name string `json:"name"`
	// PlaceholderHeight is the height in pixels of the placeholder that holds the widget's place while
	// its data loads, rather than the one its component takes.
	PlaceholderHeight *int64 `json:"placeholderHeight,omitzero"`
	// PollingInterval is how often its data reloads, in milliseconds.
	PollingInterval *int64 `json:"pollingInterval,omitzero"`
	// VisibleFrom is the size of the dashboard's grid from which the widget shows, so that a narrower
	// one leaves it out.
	VisibleFrom ContainerSize `json:"visibleFrom,omitzero"`
	// WhenVisible is whether its data loads once the widget scrolls into view, as a chart's does,
	// rather than right after the page.
	WhenVisible *bool `json:"whenVisible,omitzero"`
}

// Width is how wide something is at most, a modal or a page's content, by Tailwind's names for the
// sizes, as Filament's `Width` names them.
type Width string

// The values of Width.
const (
	// `sm`, 24rem.
	WidthSM Width = "sm"
	// `md`, 28rem.
	WidthMD Width = "md"
	// `lg`, 32rem.
	WidthLG Width = "lg"
	// `xl`, 36rem.
	WidthXL Width = "xl"
	// `2xl`, 42rem.
	Width2XL Width = "2xl"
	// `3xl`, 48rem.
	Width3XL Width = "3xl"
	// `4xl`, 56rem.
	Width4XL Width = "4xl"
	// `5xl`, 64rem.
	Width5XL Width = "5xl"
	// `6xl`, 72rem.
	Width6XL Width = "6xl"
	// `7xl`, 80rem.
	Width7XL Width = "7xl"
	// As wide as the page, with no bound.
	WidthFull Width = "full"
)

// MaskMoney is a money mask: the input groups the digits by three with Thousands and shows up to
// Precision digits after Decimal, while the value stays a JSON number. An input's currency reads the
// locale's.
type MaskMoney struct {
	// Decimal is the character before the decimals, such as `.`.
	Decimal string `json:"decimal"`
	// Precision is how many digits may follow the decimal character. A whole sum has none.
	Precision int `json:"precision"`
	// Thousands is the character between groups of three digits, such as `,`.
	Thousands string `json:"thousands"`
}

// ColumnLayoutType is the kind of a [ColumnLayout].
type ColumnLayoutType string

// The values of ColumnLayoutType.
const (
	// The table's column of this name.
	ColumnLayoutTypeColumn ColumnLayoutType = "column"
	// Its parts side by side, from `from` up, and stacked below it.
	ColumnLayoutTypeSplit ColumnLayoutType = "split"
	// Its parts one above the other.
	ColumnLayoutTypeStack ColumnLayoutType = "stack"
	// Its parts on a surface of their own, below the record's other parts, which the user may collapse
	// when it is collapsible.
	ColumnLayoutTypePanel ColumnLayoutType = "panel"
)

// ExprOp is the kind of an [Expr].
type ExprOp string

// The values of ExprOp.
const (
	// The value is `true`.
	ExprOpIsTrue ExprOp = "isTrue"
	// The value equals `value`. Numbers compare by value, and a number equals a string that writes it
	// in plain decimal (`-?[0-9]+(\.[0-9]+)?`), such as `2` and `"2.0"`, since a select submits its
	// options as strings. Lists compare item by item and objects key by key.
	ExprOpEq ExprOp = "eq"
	// The value equals one of `values`, as `Eq` compares them. A list value, such as a multiple
	// select's, holds when one of its items does.
	ExprOpIsIn ExprOp = "isIn"
	// The value is not `null`, a string of only whitespace, an empty list or an empty object, as
	// Laravel's `filled` sees it. `false` and `0` are filled.
	ExprOpFilled ExprOp = "filled"
	// The value is greater than `than`. Numbers compare with numbers, and a string that writes one in
	// plain decimal is one, as for `Eq`. Dates and times compare with dates and times: text as
	// `YYYY-MM-DD`, or as `YYYY-MM-DDTHH:MM` with `:SS` and a fraction of a second of 1 to 9 digits
	// optionally, and then `Z` optionally. They compare by their digits, a date alone as its midnight,
	// since the field's column type keeps instants and wall times apart. Any other value, such as
	// `null` or a number and a date, compares with nothing, so it fails.
	ExprOpGt ExprOp = "gt"
	// The value is greater than or equal to `than`, as `GT` compares them.
	ExprOpGte ExprOp = "gte"
	// The value is less than `than`, as `GT` compares them.
	ExprOpLt ExprOp = "lt"
	// The value is less than or equal to `than`, as `GT` compares them.
	ExprOpLte ExprOp = "lte"
	// The value is text that holds `value`, case-sensitively. Any other value fails.
	ExprOpContains ExprOp = "contains"
	// The value is text that starts with `value`, case-sensitively. Any other value fails.
	ExprOpStartsWith ExprOp = "startsWith"
	// The value is a list of more than `count` items. Any other value, such as `null`, fails.
	ExprOpCountGt ExprOp = "countGt"
	// Every condition holds. With none, it holds.
	ExprOpAnd ExprOp = "and"
	// At least one condition holds. With none, it doesn't.
	ExprOpOr ExprOp = "or"
	// The condition doesn't hold.
	ExprOpNot ExprOp = "not"
)

// FieldSlotType is the kind of a [FieldSlot].
type FieldSlotType string

// The values of FieldSlotType.
const (
	// A short text, an icon, or both.
	FieldSlotTypeText FieldSlotType = "text"
	// How many characters the field's value holds, out of its `maxLength` when it has one, as the user
	// types.
	FieldSlotTypeCharacterCount FieldSlotType = "characterCount"
)

// FiltersFormComponentKind is the kind of a [FiltersFormComponent].
type FiltersFormComponentKind string

// The values of FiltersFormComponentKind.
const (
	// The filters in columns of equal width at each size of their container.
	FiltersFormComponentKindGrid FiltersFormComponentKind = "grid"
	// The filters under a heading, in columns of their own.
	FiltersFormComponentKindSection FiltersFormComponentKind = "section"
)

// FormTransformType is the kind of a [FormTransform].
type FormTransformType string

// The values of FormTransformType.
const (
	// Sets `field` to the value of `from`, as `using` turns it into the field's, as if the user had
	// typed it.
	FormTransformTypeSet FormTransformType = "set"
	// Copies the value of `field` to the clipboard.
	FormTransformTypeCopy FormTransformType = "copy"
)
