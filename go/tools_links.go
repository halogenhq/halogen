package halogen

import (
	"context"
	"fmt"
	"net/url"
	"slices"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// The pages of the panel that open an action's modal from their address, where the user of a client that takes no form
// confirms its run. Core's actionLink reads what an address names. A panel without UI has none, nor has one with tenants
// outside them.
func (p *panel) showsPages(ctx context.Context) bool {
	_, hasTenant := tenantOf(ctx)

	return !p.withoutUI && (p.tenancy == nil || hasTenant)
}

// linkedRecords is how many records' keys an address holds.
const linkedRecords = 100

// runPage is the page that opens action on the records of keys, or on none. It is "" for an action that no page shows
// there, and for more records than an address holds.
func (e exposed) runPage(ctx context.Context, action *bind.Action, run programRun, keys []string) (string, error) {
	if !e.panel.showsPages(ctx) {
		return "", nil
	}
	names := url.Values{}
	switch run.target {
	case runsOnRecord:
		version := ""
		if run.versions.of != nil {
			version, _ = run.versions.of(run.key)
		}
		return e.recordActionPage(ctx, action.Schema.Name, run.key, version)
	case runsOnRecords:
		if len(keys) == 0 || len(keys) > linkedRecords {
			return "", nil
		}
		names["records[]"] = keys
		for _, key := range keys {
			if !e.requiresVersions(action) {
				break
			}
			if version, sent := run.versions.of(key); sent {
				tag, err := tagOf(key, schema.StringVersion(version))
				if err != nil {
					return "", err
				}
				names.Set(fmt.Sprintf("versions[%s]", key), string(tag))
			}
		}
	}
	verb := "index"
	if run.target == runsOnResource && !e.placesAt(action.Schema.Name, placeIndexHeader) && !e.placesAt(action.Schema.Name, placeToolbar) {
		if !e.placesAt(action.Schema.Name, placeCreateHeader) {
			return "", nil
		}
		verb = "create"
	}
	page, err := pageURL(ctx, e.resource, verb, "")

	return addressOf(page, action.Schema.Name, names), err
}

// recordActionPage is the page that opens the action name on the record of key: the list, for an action of its rows, or
// else the record's page whose header holds it.
func (e exposed) recordActionPage(ctx context.Context, name, key, version string) (string, error) {
	if !e.panel.showsPages(ctx) {
		return "", nil
	}
	var page string
	var err error
	switch {
	case e.placesAt(name, placeRecord):
		page, err = pageURL(ctx, e.resource, "index", "")
	case e.placesAt(name, placeEditHeader):
		page, err = pageURL(ctx, e.resource, "edit", key)
	case e.placesAt(name, placeViewHeader):
		page, err = pageURL(ctx, e.resource, "show", key)
	default:
		held := slices.IndexFunc(e.resource.recordPages(), func(page *recordPage) bool {
			_, ok := findAction(page.boundHeader, name)
			return ok
		})
		if held < 0 {
			return "", nil
		}
		if page, err = pageURL(ctx, e.resource, "index", ""); err == nil {
			page += "/" + url.PathEscape(key) + "/" + e.resource.recordPages()[held].slug
		}
	}
	names := url.Values{"record": {key}}
	if version != "" {
		tag, err := tagOf(key, schema.StringVersion(version))
		if err != nil {
			return "", err
		}
		names.Set("version", string(tag))
	}

	return addressOf(page, name, names), err
}

func (e exposed) placesAt(name string, place actionPlace) bool {
	_, ok := findAction(e.pages().placed(place), name)

	return ok
}

// actionPage is the page whose header holds the action. It is "" for the panel's own, which no page shows.
func (o panelRun) actionPage(ctx context.Context) (string, error) {
	if o.page == nil || !o.panel.showsPages(ctx) {
		return "", nil
	}
	page, err := panelURL(ctx, o.page.path(), "show")

	return addressOf(page, o.action.Schema.Name, url.Values{}), err
}

func addressOf(page, action string, names url.Values) string {
	names.Set("action", action)

	return page + "?" + names.Encode()
}
