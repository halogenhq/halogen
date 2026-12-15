package parity

import (
	"context"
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
		"v1/record-actions.json":           recordActions,
		"v1/action-presentation.json":      actionPresentation,
		"v1/toolbar-actions.json":          toolbarActions,
		"v1/optimistic-actions.json":       optimisticActions,
		"v1/relation-manager-actions.json": relationManagerActions,
		"v1/form-actions.json":             formActions,
		"v1/section-actions.json":          sectionActions,
		"v1/layout-options.json":           layoutOptionsWithActions,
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

// actionsOf returns the posts' resource with a title column, whose row
// actions and toolbar actions place sets.
func actionsOf(t testing.TB, place func(r *halogen.Resource[post, staff]) *halogen.Resource[post, staff]) schema.Resource {
	t.Helper()

	return placedOf(t, func(p *post) *table.Table { return table.New(table.NewTextColumn(&p.Title)) }, place)
}

// onRows sets the row actions of a case, and no toolbar actions.
func onRows(items ...action.Item) func(r *halogen.Resource[post, staff]) *halogen.Resource[post, staff] {
	return func(r *halogen.Resource[post, staff]) *halogen.Resource[post, staff] {
		return r.RecordActions(items...).ToolbarActions()
	}
}

func recordActions(t testing.TB) []halogentest.Parts {
	return []halogentest.Parts{
		{Resource: new(actionsOf(t, onRows(action.NewViewAction(), action.NewEditAction(), action.NewDeleteAction())))},
		{Resource: new(actionsOf(t, onRows(action.NewDeleteAction())))},
		{Resource: new(actionsOf(t, onRows(action.NewViewAction().InModal())))},
		{Resource: new(actionsOf(t, onRows(
			action.NewRecordAction(Feature{}),
			action.NewRecordAction(Pin{}),
			action.NewRecordAction(Archive{}),
			action.NewURLAction[post]("View on the blog").
				URLFunc(func(context.Context, *post) (string, error) { return "https://forge.example/rust", nil }).
				OpenURLInNewTab(),
		)))},
		{Resource: new(actionsOf(t, onRows(action.NewRecordAction(Publish{}))))},
		{Resource: new(actionsOf(t, onRows(action.NewRecordAction(HandOver{}))))},
		{Resource: new(actionsOf(t, onRows(action.NewActionGroup(
			action.NewRecordAction(Unpublish{}),
			action.NewRecordAction(Duplicate{}),
			action.NewURLAction[post]("Preview").URLFunc(func(context.Context, *post) (string, error) { return "/preview/1", nil }),
		))))},
	}
}

func actionPresentation(t testing.TB) []halogentest.Parts {
	return []halogentest.Parts{
		{Resource: new(actionsOf(t, onRows(
			action.NewRecordAction(Feature{}).Badge().Color(schema.ColorInfo),
			action.NewRecordAction(Pin{}).Outlined().Size(schema.ActionSizeLG).IconPosition(schema.IconPositionAfter),
			action.NewRecordAction(Archive{}).Button().LabeledFrom(schema.ContainerSizeLG),
			action.NewRecordAction(Duplicate{}).CountBadge(schema.NavigationBadge{Label: "3", Color: schema.ColorWarning}),
		)))},
		{Resource: new(actionsOf(t, onRows(action.NewActionGroup(
			action.NewRecordAction(Duplicate{}),
			action.NewActionGroup(action.NewRecordAction(Unpublish{})).Label("Danger zone"),
		).DropdownPlacement(schema.DropdownPlacementTopStart).DropdownWidth(schema.WidthSM).MaxHeight(240))))},
		{Resource: new(actionsOf(t, onRows(action.NewActionGroup(action.NewRecordAction(Pin{}), action.NewRecordAction(Archive{})).ButtonGroup())))},
	}
}

func toolbarActions(t testing.TB) []halogentest.Parts {
	onToolbar := func(items ...action.Item) func(r *halogen.Resource[post, staff]) *halogen.Resource[post, staff] {
		return func(r *halogen.Resource[post, staff]) *halogen.Resource[post, staff] {
			return r.RecordActions().ToolbarActions(items...)
		}
	}

	return []halogentest.Parts{
		{Resource: new(actionsOf(t, onToolbar(action.NewBulkAction(PublishSelected{}), action.NewDeleteBulkAction())))},
		{Resource: new(actionsOf(t, onToolbar(action.NewActionGroup(action.NewBulkAction(ArchiveSelected{}), action.NewBulkAction(FeatureSelected{})))))},
	}
}

func optimisticActions(t testing.TB) []halogentest.Parts {
	return []halogentest.Parts{
		{Resource: new(actionsOf(t, func(r *halogen.Resource[post, staff]) *halogen.Resource[post, staff] {
			return r.RecordActions().ToolbarActions(action.NewBulkAction(DraftSelected{}))
		}))},
	}
}

func formActions(t testing.TB) []halogentest.Parts {
	return []halogentest.Parts{
		{Form: new(formOf(t, func(p *post) *form.Form {
			return form.New(
				form.NewTextInput(&p.Title).HintAction(action.NewFormAction(ShortenTitle{})),
				form.NewTextInput(&p.Slug).
					HintAction(action.NewSetClientAction("Generate from title", &p.Slug, &p.Title, schema.DeriveTransformSlug)).
					SuffixAction(action.NewCopyClientAction("Copy slug", &p.Slug).Icon("copy").IconButton()),
				form.NewTextInput(&p.Keywords).PrefixAction(action.NewFormAction(SuggestKeywords{})),
				form.NewActions(action.NewFormAction(CheckLinks{})),
			)
		}))},
	}
}

func sectionActions(t testing.TB) []halogentest.Parts {
	return []halogentest.Parts{
		{Form: new(formOf(t, func(p *post) *form.Form {
			return form.New(form.NewSection("Search").
				FooterActions(action.NewSaveSectionAction()).
				Schema(form.NewTextInput(&p.Keywords)))
		}))},
	}
}

// layoutOptionsWithActions builds every case of forms/layout-options: those
// of layoutOptions, and the two whose section and callout show form actions.
func layoutOptionsWithActions(t testing.TB) []halogentest.Parts {
	others := layoutOptions(t)
	flex := halogentest.Parts{Form: new(formOf(t, func(p *post) *form.Form {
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
	}))}
	content := halogentest.Parts{Form: new(formOf(t, func(*post) *form.Form {
		return form.New(
			form.NewEmptyState("No sources yet").Icon("inbox").Description("Sources show here once the post cites some."),
			form.NewText("Readers see a post once it is published.").Color(schema.ColorWarning),
			form.NewIcon("lock").Label("Locked"),
			form.NewImage("/storage/covers/rust.jpg", "The cover").Width(320),
			form.NewDecorativeImage("/storage/rule.png"),
			form.NewUnorderedList("Pick the date", "Check the cover"),
			form.NewCallout("Links").
				Description("Check them before publishing.").
				Status(schema.StatusInfo).
				ControlActions(action.NewFormAction(ShortenTitle{})).
				FooterActions(action.NewFormAction(CheckLinks{})),
		)
	}))}

	return append([]halogentest.Parts{flex, others[0], content}, others[1:]...)
}

// managerOf returns the posts' resource as a relation manager's table
// shows it: a title column, the header's actions and the rows' actions.
func managerOf(t testing.TB, header []action.Item, rows []action.Item) schema.Resource {
	t.Helper()
	shown := actionsOf(t, func(r *halogen.Resource[post, staff]) *halogen.Resource[post, staff] {
		return r.RecordActions(rows...).ToolbarActions()
	})
	translator, err := i18n.NewTranslator()
	if err != nil {
		t.Fatal(err)
	}
	probe, _ := bind.NewProbe[post]()
	target := bind.ActionTarget{Probe: probe, Model: reflect.TypeFor[post](), User: reflect.TypeFor[staff]()}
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

	return shown
}

func relationManagerActions(t testing.TB) []halogentest.Parts {
	return []halogentest.Parts{
		{Resource: new(managerOf(t, []action.Item{action.NewCreateAction(), action.NewAttachAction()}, []action.Item{action.NewEditAction(), action.NewDetachAction()}))},
		{Resource: new(managerOf(t, []action.Item{action.NewAssociateAction()}, []action.Item{action.NewDeleteAction(), action.NewDissociateAction()}))},
	}
}
