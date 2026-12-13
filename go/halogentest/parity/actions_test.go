package parity

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"maps"
	"reflect"
	"testing"
	"time"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

func init() {
	maps.Copy(declarations, halogentest.Declarations{
		"actions/record-actions":           recordActions,
		"actions/action-presentation":      actionPresentation,
		"actions/toolbar-actions":          toolbarActions,
		"actions/optimistic-actions":       optimisticActions,
		"actions/relation-manager-actions": relationManagerActions,
		"forms/form-actions":               formActions,
		"forms/section-actions":            sectionActions,
		"forms/layout-options":             layoutOptionsWithActions,
	})
}

// runs is what every action of the cases does: it allows everyone and
// changes nothing.
type runs struct{}

func (runs) Authorize(context.Context, *staff, *post) error { return nil }

func (runs) Handle(context.Context, *post, *staff, struct{}) (*action.Result, error) {
	return action.None(), nil
}

type Feature struct{ runs }

func (Feature) Definition(d *action.Definition[post, struct{}]) *action.Definition[post, struct{}] {
	return d.Label("Feature").Icon("star")
}

type Archive struct{ runs }

func (Archive) Definition(d *action.Definition[post, struct{}]) *action.Definition[post, struct{}] {
	return d.Label("Archive").Icon("archive").Color(schema.ColorWarning).IconButton().Tooltip("Move to the archive")
}

type Pin struct{ runs }

func (Pin) Definition(d *action.Definition[post, struct{}]) *action.Definition[post, struct{}] {
	return d.Label("Pin").Button().Color(schema.ColorPrimary)
}

type Unpublish struct{ runs }

func (Unpublish) Definition(d *action.Definition[post, struct{}]) *action.Definition[post, struct{}] {
	return d.Label("Unpublish").Color(schema.ColorDanger).RequiresConfirmation()
}

type Duplicate struct{ runs }

func (Duplicate) Definition(d *action.Definition[post, struct{}]) *action.Definition[post, struct{}] {
	return d.Label("Duplicate").Icon("copy")
}

type publishInput struct {
	PublishedAt *time.Time `json:"published_at"`
}

type Publish struct{}

func (Publish) Definition(d *action.Definition[post, publishInput]) *action.Definition[post, publishInput] {
	return d.Label("Publish").
		Color(schema.ColorSuccess).
		RequiresConfirmation().
		ModalHeading("Publish the post").
		ModalDescription("Readers see it at once.").
		ModalSubmitActionLabel("Publish now").
		ModalIcon("send").
		Schema(func(in *publishInput) []form.Component {
			return []form.Component{form.NewDateTimePicker(&in.PublishedAt).Label("Publish at")}
		})
}

func (Publish) Authorize(context.Context, *staff, *post) error { return nil }

func (Publish) Handle(context.Context, *post, *staff, publishInput) (*action.Result, error) {
	return action.None(), nil
}

type handOverInput struct {
	Reason string `json:"reason"`
}

type HandOver struct{}

func (HandOver) Definition(d *action.Definition[post, handOverInput]) *action.Definition[post, handOverInput] {
	return d.Label("Hand over").
		SlideOver().
		ModalWidth(schema.WidthLG).
		Schema(func(in *handOverInput) []form.Component {
			return []form.Component{form.NewTextInput(&in.Reason).Required()}
		})
}

func (HandOver) Authorize(context.Context, *staff, *post) error { return nil }

func (HandOver) Handle(context.Context, *post, *staff, handOverInput) (*action.Result, error) {
	return action.None(), nil
}

// runsEach is what every bulk action of the cases does on each record.
type runsEach struct{}

func (runsEach) Authorize(context.Context, *staff, *post) error { return nil }

func (runsEach) Handle(context.Context, *post, *staff, struct{}) error { return nil }

type PublishSelected struct{ runsEach }

func (PublishSelected) Definition(d *action.Definition[post, struct{}]) *action.Definition[post, struct{}] {
	return d.Label("Publish selected").Color(schema.ColorSuccess).RequiresConfirmation().DeselectRecordsAfterCompletion()
}

type ArchiveSelected struct{ runsEach }

func (ArchiveSelected) Definition(d *action.Definition[post, struct{}]) *action.Definition[post, struct{}] {
	return d.Label("Archive selected").Icon("archive")
}

type FeatureSelected struct{ runsEach }

func (FeatureSelected) Definition(d *action.Definition[post, struct{}]) *action.Definition[post, struct{}] {
	return d.Label("Feature selected")
}

type DraftSelected struct{ runsEach }

func (DraftSelected) Definition(d *action.Definition[post, struct{}]) *action.Definition[post, struct{}] {
	return d.Label("Return to draft").Optimistic(func(p *post) *action.RowPatch {
		return action.NewRowPatch().Set(&p.Status, "draft")
	})
}

// runsOnForm is what every form action of the cases does: it allows
// everyone and changes nothing.
type runsOnForm struct{}

func (runsOnForm) Authorize(context.Context, *staff, *post) error { return nil }

func (runsOnForm) Handle(context.Context, *form.State, *post, *staff) (*action.Result, error) {
	return action.None(), nil
}

type SuggestKeywords struct{ runsOnForm }

func (SuggestKeywords) Definition(d *action.Definition[post, struct{}]) *action.Definition[post, struct{}] {
	return d.Label("Suggest keywords").Icon("star").IconButton()
}

type CheckLinks struct{ runsOnForm }

func (CheckLinks) Definition(d *action.Definition[post, struct{}]) *action.Definition[post, struct{}] {
	return d.Label("Check links").RequiresConfirmation()
}

type ShortenTitle struct{ runsOnForm }

func (ShortenTitle) Definition(d *action.Definition[post, struct{}]) *action.Definition[post, struct{}] {
	return d.Label("Shorten").Link()
}

// actionsCase is a case of an actions' corpus file: the posts' list with a
// title column, whose row actions and toolbar actions place sets, its
// records, and what the list shows.
func actionsCase(t testing.TB, name string, place func(r *halogen.Resource[post, staff]) *halogen.Resource[post, staff], records jsontext.Value, expect ...any) map[string]any {
	t.Helper()
	columns := func(p *post) *table.Table { return table.New(table.NewTextColumn(&p.Title)) }
	resource := place(halogen.NewResource[post, staff]().Policy(allowAll[post]()).Table(columns))
	if err := resource.Boot(); err != nil {
		t.Fatal(err)
	}
	listed := listCase(t, name, columns, records, expect...)
	shown := listed["resource"].(schema.Resource)
	built := declared(t, resource)
	shown.Table.RecordActions, shown.Table.ToolbarActions = built.Table.RecordActions, built.Table.ToolbarActions
	listed["resource"] = shown

	return listed
}

// clicking adds what the case clicks before it looks.
func clicking(listed map[string]any, click ...any) map[string]any {
	if len(click) == 1 {
		listed["click"] = click[0]
	} else {
		listed["click"] = click
	}

	return listed
}

// onRows sets the row actions of a case, and no toolbar actions.
func onRows(items ...halogen.ActionItem) func(r *halogen.Resource[post, staff]) *halogen.Resource[post, staff] {
	return func(r *halogen.Resource[post, staff]) *halogen.Resource[post, staff] {
		return r.RecordActions(items...).ToolbarActions()
	}
}

func firstPost(t testing.TB) jsontext.Value {
	t.Helper()
	var records []jsontext.Value
	if err := json.Unmarshal(posts, &records); err != nil {
		t.Fatal(err)
	}

	return jsontext.Value("[" + string(records[0]) + "]")
}

var openRowActions = roleNamed("button", "table.actions.open")

func recordActions(t testing.TB) []any {
	first := firstPost(t)

	return []any{
		clicking(actionsCase(t, "the built-in edit, view and delete",
			onRows(action.NewViewAction(), action.NewEditAction(), action.NewDeleteAction()), first,
			roleNamed("menuitem", "actions.view"), roleNamed("menuitem", "actions.edit"), roleNamed("menuitem", "actions.delete"),
		), openRowActions),
		clicking(actionsCase(t, "the built-in delete's confirmation",
			onRows(action.NewDeleteAction()), first,
			map[string]any{"role": "alertdialog"},
		), openRowActions, roleNamed("menuitem", "actions.delete")),
		clicking(actionsCase(t, "the built-in view in a modal",
			onRows(action.NewViewAction().InModal()), first,
			map[string]any{"role": "dialog"},
		), openRowActions, roleNamed("menuitem", "actions.view")),
		clicking(actionsCase(t, "a link, a button and an icon button, with colors, icons and a tooltip",
			onRows(
				action.NewRecordAction(Feature{}),
				action.NewRecordAction(Pin{}),
				action.NewRecordAction(Archive{}),
				action.NewURLAction[post]("View on the blog").
					URLFunc(func(context.Context, *post) (string, error) { return "https://forge.example/rust", nil }).
					OpenURLInNewTab(),
			), first,
			role("menuitem", "Pin"), role("menuitem", "Archive"), role("menuitem", "View on the blog"),
		), openRowActions),
		clicking(actionsCase(t, "a confirmation with its own heading, description, button and icon, and a field",
			onRows(action.NewRecordAction(Publish{})), first,
			map[string]any{"role": "dialog", "name": "Publish the post"}, text("Readers see it at once."), role("button", "Publish now"), label("Publish at"),
		), role("button", "Publish")),
		clicking(actionsCase(t, "a slide-over with a required field",
			onRows(action.NewRecordAction(HandOver{})), first,
			map[string]any{"role": "dialog"}, role("textbox", "Reason"),
		), role("button", "Hand over")),
		clicking(actionsCase(t, "a group of actions in a menu",
			onRows(action.NewActionGroup(
				action.NewRecordAction(Unpublish{}),
				action.NewRecordAction(Duplicate{}),
				action.NewURLAction[post]("Preview").URLFunc(func(context.Context, *post) (string, error) { return "/preview/1", nil }),
			)), first,
			role("menuitem", "Unpublish"), role("menuitem", "Duplicate"), role("menuitem", "Preview"),
		), openRowActions),
	}
}

func actionPresentation(t testing.TB) []any {
	first := firstPost(t)

	return []any{
		clicking(actionsCase(t, "a badge, an outlined large button with its icon after its label, a label from md up and a count badge",
			onRows(
				action.NewRecordAction(Feature{}).Badge().Color(schema.ColorInfo),
				action.NewRecordAction(Pin{}).Outlined().Size(schema.ActionSizeLG).IconPosition(schema.IconPositionAfter),
				action.NewRecordAction(Archive{}).Button().LabeledFrom(schema.ContainerSizeLG),
				action.NewRecordAction(Duplicate{}).CountBadge(schema.NavigationBadge{Label: "3", Color: schema.ColorWarning}),
			), first,
			role("menuitem", "Pin"), role("menuitem", "Archive"), text("3"),
		), openRowActions),
		clicking(actionsCase(t, "a menu with a labelled section, placed above its trigger, narrow and short",
			onRows(action.NewActionGroup(
				action.NewRecordAction(Duplicate{}),
				action.NewActionGroup(action.NewRecordAction(Unpublish{})).Label("Danger zone"),
			).DropdownPlacement(schema.DropdownPlacementTopStart).DropdownWidth(schema.WidthSM).MaxHeight(240)), first,
			role("menuitem", "Duplicate"), text("Danger zone"), role("menuitem", "Unpublish"),
		), openRowActions),
		actionsCase(t, "a button group",
			onRows(action.NewActionGroup(action.NewRecordAction(Pin{}), action.NewRecordAction(Archive{})).ButtonGroup()), first,
			map[string]any{"role": "group"}, role("button", "Pin"), role("button", "Archive"),
		),
	}
}

func toolbarActions(t testing.TB) []any {
	onToolbar := func(items ...halogen.ActionItem) func(r *halogen.Resource[post, staff]) *halogen.Resource[post, staff] {
		return func(r *halogen.Resource[post, staff]) *halogen.Resource[post, staff] {
			return r.RecordActions().ToolbarActions(items...)
		}
	}
	selectRow := roleNamed("checkbox", "table.selection.select_row")

	return []any{
		clicking(actionsCase(t, "the built-in delete and actions of the host, once a row is selected",
			onToolbar(action.NewBulkAction(PublishSelected{}), action.NewDeleteBulkAction()), posts,
			role("button", "Publish selected"), roleNamed("button", "table.selection.delete"),
		), selectRow),
		clicking(actionsCase(t, "a group of bulk actions",
			onToolbar(action.NewActionGroup(action.NewBulkAction(ArchiveSelected{}), action.NewBulkAction(FeatureSelected{}))), posts,
			role("button", "Archive selected"), role("button", "Feature selected"),
		), selectRow),
	}
}

func optimisticActions(t testing.TB) []any {
	return []any{
		clicking(actionsCase(t, "a bulk action whose selected rows show its outcome at once",
			func(r *halogen.Resource[post, staff]) *halogen.Resource[post, staff] {
				return r.RecordActions().ToolbarActions(action.NewBulkAction(DraftSelected{}))
			}, posts,
			role("button", "Return to draft"),
		), roleNamed("checkbox", "table.selection.select_row")),
	}
}

func formActions(t testing.TB) []any {
	return []any{withProps(
		formCase("actions beside a field's hint, inside its input's box and in a row among the form's components, which the browser runs alone or the server runs on the form's state", halogen.OperationCreate,
			formOf(t, func(p *post) *form.Form {
				return form.New(
					form.NewTextInput(&p.Title).HintAction(action.NewFormAction(ShortenTitle{})),
					form.NewTextInput(&p.Slug).
						HintAction(action.NewSetClientAction("Generate from title", &p.Slug, &p.Title, schema.DeriveTransformSlug)).
						SuffixAction(action.NewCopyClientAction("Copy slug", &p.Slug).Icon("copy").IconButton()),
					form.NewTextInput(&p.Keywords).PrefixAction(action.NewFormAction(SuggestKeywords{})),
					form.NewActions(action.NewFormAction(CheckLinks{})),
				)
			}),
			map[string]any{"title": "Hello, World!"},
			label("Title"), role("button", "Shorten"), role("button", "Generate from title"), role("button", "Copy slug"), role("button", "Suggest keywords"), role("button", "Check links"),
		),
		map[string]any{"formActions": map[string]any{"shorten-title": map[string]any{}, "suggest-keywords": map[string]any{}, "check-links": map[string]any{}}},
	)}
}

func sectionActions(t testing.TB) []any {
	return []any{formCase("a section that saves alone on the edit page", halogen.OperationEdit,
		formOf(t, func(p *post) *form.Form {
			return form.New(form.NewSection("Search").
				FooterActions(action.NewSaveSectionAction()).
				Schema(form.NewTextInput(&p.Keywords)))
		}),
		map[string]any{"keywords": "rust, wasm"},
		role("heading", "Search"), role("textbox", "Keywords"),
	)}
}

// layoutOptionsWithActions builds every case of forms/layout-options: those
// of layoutOptions, and the two whose section and callout show form actions.
func layoutOptionsWithActions(t testing.TB) []any {
	others := layoutOptions(t)
	flex := withProps(
		formCase("a main column beside an aside in a Flex row, with fused fields and a section's header action", halogen.OperationEdit,
			formOf(t, func(p *post) *form.Form {
				return form.New(form.NewFlex().From(schema.ContainerSize4XL).Schema(
					form.NewGroup().Schema(
						form.NewTextInput(&p.Title),
						form.NewFusedGroup("Slug and keywords").
							Columns(3).
							Schema(form.NewTextInput(&p.Slug), form.NewTextInput(&p.Keywords).ColumnSpan(2)),
					),
					form.NewGroup().WithoutGrow().Schema(
						form.NewSection("Publishing").
							Icon("eye").
							Compact().
							HeaderActions(action.NewFormAction(CheckLinks{})).
							Schema(form.NewToggle(&p.Published)),
						form.NewSection("Search engines").
							Secondary().
							Collapsible().
							PersistCollapsed().
							Schema(form.NewTextInput(&p.Excerpt)),
					),
				))
			}),
			map[string]any{"title": "Rust in production", "slug": "rust", "keywords": "rust", "published": true},
			role("textbox", "Title"), role("group", "Slug and keywords"), role("textbox", "Slug"), role("heading", "Publishing"), role("button", "Check links"), role("button", "Search engines"),
		),
		map[string]any{"formActions": map[string]any{"check-links": map[string]any{}}},
	)
	content := withProps(
		formCase("content among a form's components: a placeholder, text, an icon, an image, a list and a callout's actions", halogen.OperationCreate,
			formOf(t, func(*post) *form.Form {
				return form.New(
					form.NewEmptyState("No sources yet").Icon("inbox").Description("Sources show here once the post cites some."),
					form.NewText("Readers see a post once it is published.").Color(schema.ColorWarning),
					form.NewIcon("lock").Label("Locked"),
					form.NewImage("/storage/covers/rust.jpg", "The cover").Width(320),
					form.NewDecorativeImage("/storage/rule.png"),
					form.NewUnorderedList("Pick the date", "Check the cover"),
					form.NewCallout("Links").
						Description("Check them before publishing.").
						Status(halogen.StatusInfo).
						ControlActions(action.NewFormAction(ShortenTitle{})).
						FooterActions(action.NewFormAction(CheckLinks{})),
				)
			}),
			none,
			text("No sources yet"), text("Sources show here once the post cites some."), text("Readers see a post once it is published."), role("img", "Locked"), role("img", "The cover"), text("Pick the date"), role("button", "Shorten"), role("button", "Check links"),
		),
		map[string]any{"formActions": map[string]any{"shorten-title": map[string]any{}, "check-links": map[string]any{}}},
	)

	return append([]any{flex, others[0], content}, others[1:]...)
}

// managerCase is a case of a relation manager's actions: the posts' table
// with a title column, the header's actions and the rows' actions.
func managerCase(t testing.TB, name string, header []halogen.ActionItem, rows []halogen.ActionItem, expect ...any) map[string]any {
	t.Helper()
	listed := actionsCase(t, name, func(r *halogen.Resource[post, staff]) *halogen.Resource[post, staff] {
		return r.RecordActions(rows...).ToolbarActions()
	}, firstPost(t), expect...)
	translator, err := i18n.NewTranslator()
	if err != nil {
		t.Fatal(err)
	}
	probe, _ := bind.NewProbe[post]()
	target := bind.ActionTarget{Probe: probe, Model: reflect.TypeFor[post](), User: reflect.TypeFor[staff]()}
	shown := listed["resource"].(schema.Resource)
	for _, item := range header {
		bound, err := item.BindAction(target)
		if err != nil {
			t.Fatal(err)
		}
		key, replace := bound.Action.LabelKey, bound.Action.LabelReplace
		if bound.Action.Builtin == bind.BuiltinCreate && key != "" {
			// The manager words its Create for the related records' model.
			key, replace = "resources.actions.new", map[string]string{"label": "post"}
		}
		action := bound.Action.Schema
		action.Label = i18n.Replace(translator.Message(i18n.English, key), replace)
		shown.Table.HeaderActions = append(shown.Table.HeaderActions, schema.ActionItem{Action: &action})
	}
	listed["resource"] = shown

	return listed
}

func relationManagerActions(t testing.TB) []any {
	return []any{
		managerCase(t, "a many-to-many manager's create, attach, edit and detach",
			[]halogen.ActionItem{action.NewCreateAction(), action.NewAttachAction()},
			[]halogen.ActionItem{action.NewEditAction(), action.NewDetachAction()},
			map[string]any{"role": "button", "name": map[string]any{"message": "resources.actions.new", "replace": map[string]any{"label": "post"}}},
			roleNamed("button", "actions.attach"),
			roleNamed("button", "actions.edit"), openRowActions,
		),
		managerCase(t, "a one-to-many manager's associate, delete and dissociate",
			[]halogen.ActionItem{action.NewAssociateAction()},
			[]halogen.ActionItem{action.NewDeleteAction(), action.NewDissociateAction()},
			roleNamed("button", "actions.associate"), openRowActions,
		),
	}
}
