// Package pages holds the props of Halogen's Inertia pages, one type per
// page, named after the contract's definition without its Props suffix.
// Each holds the page's own props, never the shared ones, which a page's
// prop of the same name would replace, and renders with
// [inertia.RenderPage]. A field is go/schema's type of the same prop, or an
// *inertia.Prop where the page sends the prop as a lazy, deferred, optional,
// once or live prop; such a field is omitzero, since a nil *inertia.Prop
// can't render.
package pages

import (
	"context"
	"encoding/json/jsontext"
	"maps"
	"reflect"
	"strings"

	"go.laravel.com/inertia"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/schema"
)

// Render renders page with keyed, the props whose names the page learns as
// it renders, such as widget:{name} and relationManager:{name}, which no
// field of page can name, and with inertia.RenderPage when it has none. It
// names page's fields as inertia.RenderPage does.
func Render(page inertia.Page, keyed inertia.Props) *web.Response {
	if len(keyed) == 0 {
		return inertia.RenderPage(page)
	}
	// Goes once RenderPage sends keyed props (the roadmap's LG22).
	props := inertia.Props{}
	for field, value := range reflect.Indirect(reflect.ValueOf(page)).Fields() {
		name, options, _ := strings.Cut(field.Tag.Get("json"), ",")
		if !field.IsExported() || name == "-" || strings.Contains(options, "omitzero") && value.IsZero() {
			continue
		}
		props[name] = value.Interface()
	}
	maps.Copy(props, keyed)

	return inertia.Render(page.Component(), props)
}

// RenderInBrowser renders page as inertia.RenderPage does, and never on the
// SSR server: a guest's page, which may hold a secret, or a host's, which the
// panel's bundle lacks.
func RenderInBrowser(r *web.Request, page inertia.Page) *web.Response {
	inertia.WithoutSSR(r)

	return inertia.RenderPage(page)
}

// Value returns a prop that holds value, which loads with the page as a
// plain value does, for a field that other pages fill with a lazy prop.
func Value[T any](value T) *inertia.Prop {
	return inertia.Lazy(func(context.Context) (T, error) { return value, nil })
}

// Null returns a prop that is null, for a page that has none of what the
// prop holds where the contract writes null rather than leaving it out.
func Null() *inertia.Prop {
	return Value[any](nil)
}

// ActivityIndex is the props of the panel's activity log,
// Halogen/Activity/Index.
type ActivityIndex struct {
	Can             schema.RecordAbilities `json:"can"`
	Query           schema.TableQuery      `json:"query"`
	RecordIconNodes schema.IconNodes       `json:"recordIconNodes,omitzero"`
	RecordURLs      schema.RecordURLs      `json:"recordUrls"`
	Records         schema.Records         `json:"records"`
	Resource        schema.Resource        `json:"resource"`
}

// Component returns the page's Inertia component.
func (ActivityIndex) Component() string { return string(schema.PageComponentActivityIndex) }

// ScreensIndex is the props of the page that lists the saved screens,
// Halogen/Screens/Index.
type ScreensIndex struct {
	Screens []schema.SavedScreen `json:"screens"`
}

// Component returns the page's Inertia component.
func (ScreensIndex) Component() string { return string(schema.PageComponentScreensIndex) }

// ScreensShow is the props of a screen's page, Halogen/Screens/Show: a saved
// one, or one of a conversation that nobody saved.
type ScreensShow struct {
	Saved  *schema.SavedScreen  `json:"saved,omitzero"`
	Source *schema.ScreenSource `json:"source,omitzero"`
	View   schema.ScreenView    `json:"view"`
}

// Component returns the page's Inertia component.
func (ScreensShow) Component() string { return string(schema.PageComponentScreensShow) }

// Dashboard is the props of a dashboard's page, Halogen/Dashboard, whose
// widgets' data are keyed props: the panel's home without a dashboard
// sends its guide or the resources that a policy hides instead.
type Dashboard struct {
	ActionBadges        *inertia.Prop                              `json:"actionBadges,omitzero"`
	ActionStates        map[string]schema.RecordActionState        `json:"actionStates,omitzero"`
	Breadcrumbs         []schema.Breadcrumb                        `json:"breadcrumbs,omitzero"`
	Dashboard           schema.Nullable[schema.Dashboard]          `json:"dashboard,omitzero"`
	FilterErrors        schema.Nullable[map[string]string]         `json:"filterErrors,omitzero"`
	Filters             schema.Nullable[map[string]jsontext.Value] `json:"filters,omitzero"`
	Guide               *schema.HomeGuide                          `json:"guide,omitzero"`
	HiddenResources     []schema.HiddenResource                    `json:"hiddenResources,omitzero"`
	IconNodes           *inertia.Prop                              `json:"iconNodes,omitzero"`
	OptionLabels        schema.Nullable[schema.OptionLabels]       `json:"optionLabels,omitzero"`
	SubNavigation       []schema.SubNavigationItem                 `json:"subNavigation,omitzero"`
	SubNavigationBadges *inertia.Prop                              `json:"subNavigationBadges,omitzero"`
}

// Component returns the page's Inertia component.
func (Dashboard) Component() string { return string(schema.PageComponentDashboard) }

// Error is the props of the page of a visit that failed, Halogen/Error.
type Error struct {
	Denial      *schema.ErrorDenial `json:"denial,omitzero"`
	Description *string             `json:"description,omitzero"`
	Error       schema.PageError    `json:"error"`
	RequestID   *string             `json:"requestId,omitzero"`
}

// Component returns the page's Inertia component.
func (Error) Component() string { return string(schema.PageComponentError) }

// HostPage is the props of a host's custom page, which keeps the component
// name that it registers.
type HostPage struct {
	component string

	ActionBadges        *inertia.Prop                       `json:"actionBadges,omitzero"`
	ActionStates        map[string]schema.RecordActionState `json:"actionStates,omitzero"`
	Breadcrumbs         []schema.Breadcrumb                 `json:"breadcrumbs,omitzero"`
	HeaderActions       []schema.ActionItem                 `json:"headerActions"`
	IconNodes           *inertia.Prop                       `json:"iconNodes,omitzero"`
	MaxContentWidth     schema.Nullable[schema.Width]       `json:"maxContentWidth,omitzero"`
	Props               *inertia.Prop                       `json:"props,omitzero"`
	SubNavigation       []schema.SubNavigationItem          `json:"subNavigation,omitzero"`
	SubNavigationBadges *inertia.Prop                       `json:"subNavigationBadges,omitzero"`
	Title               string                              `json:"title"`
}

// NewHostPage returns the props of the host's page whose Inertia component
// is component.
func NewHostPage(component string) *HostPage {
	return &HostPage{component: component}
}

// Component returns the page's Inertia component, the host's.
func (p HostPage) Component() string { return p.component }

// OAuthAuthorize is the props of the consent page, Halogen/OAuth/Authorize.
type OAuthAuthorize struct {
	Client            schema.OAuthClientInfo   `json:"client"`
	IsStepUp          bool                     `json:"isStepUp"`
	RedirectURI       string                   `json:"redirectUri"`
	Request           string                   `json:"request"`
	Resources         []schema.ConsentResource `json:"resources"`
	Scopes            []schema.ConsentScope    `json:"scopes"`
	SelectedResources []string                 `json:"selectedResources"`
	SelectedTenants   []string                 `json:"selectedTenants,omitzero"`
	Server            schema.OAuthServer       `json:"server"`
	TenantOptions     []schema.AITenantOption  `json:"tenantOptions,omitzero"`
	URL               string                   `json:"url"`
}

// Component returns the page's Inertia component.
func (OAuthAuthorize) Component() string { return string(schema.PageComponentOAuthAuthorize) }

// PagesShow is the props of a schema page, Halogen/Pages/Show, whose
// widgets' data are keyed props.
type PagesShow struct {
	AccountDeletion           schema.Nullable[schema.AccountDeletionState]           `json:"accountDeletion,omitzero"`
	ActionBadges              *inertia.Prop                                          `json:"actionBadges,omitzero"`
	ActionRecord              *schema.ActionRecord                                   `json:"actionRecord,omitzero"`
	ActionStates              map[string]schema.RecordActionState                    `json:"actionStates,omitzero"`
	AIAccess                  *inertia.Prop                                          `json:"aiAccess,omitzero"`
	Breadcrumbs               []schema.Breadcrumb                                    `json:"breadcrumbs,omitzero"`
	Devices                   schema.Nullable[schema.DevicesState]                   `json:"devices,omitzero"`
	Discussion                *inertia.Prop                                          `json:"discussion,omitzero"`
	DiscussionMail            schema.Nullable[schema.DiscussionMailState]            `json:"discussionMail,omitzero"`
	DownloadURLs              schema.FileURLs                                        `json:"downloadUrls"`
	EntryURLs                 map[string]string                                      `json:"entryUrls"`
	FileDetails               schema.FileDetailsByPath                               `json:"fileDetails,omitzero"`
	FileURLs                  schema.FileURLs                                        `json:"fileUrls"`
	FooterWidgets             []schema.Widget                                        `json:"footerWidgets"`
	FormActions               map[string]schema.RecordActionState                    `json:"formActions"`
	HeaderWidgets             []schema.Widget                                        `json:"headerWidgets"`
	IconNodes                 *inertia.Prop                                          `json:"iconNodes,omitzero"`
	IsProfile                 bool                                                   `json:"isProfile"`
	MultiFactorAuthentication schema.Nullable[schema.MultiFactorAuthenticationState] `json:"multiFactorAuthentication,omitzero"`
	OptionLabels              schema.Nullable[schema.OptionLabels]                   `json:"optionLabels,omitzero"`
	Page                      schema.Page                                            `json:"page"`
	Record                    schema.Nullable[schema.ResourceRecord]                 `json:"record,omitzero"`
	SubNavigation             []schema.SubNavigationItem                             `json:"subNavigation,omitzero"`
	SubNavigationBadges       *inertia.Prop                                          `json:"subNavigationBadges,omitzero"`
	Table                     *inertia.Prop                                          `json:"table,omitzero"`
	WithoutPasswordLogin      bool                                                   `json:"withoutPasswordLogin,omitzero"`
}

// Component returns the page's Inertia component.
func (PagesShow) Component() string { return string(schema.PageComponentPagesShow) }
