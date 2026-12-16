package halogen

import (
	"net/http"
	"slices"
	"strings"

	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/grid"
	"halogenhq.dev/halogen/internal/icons"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/schema"
)

// The user must see the select, be allowed to change it and list the related records, or it is a 403.
func (pg *resourcePages) fieldTable(r *web.Request) *web.Response {
	field := r.PathValue("field")
	offered, err := pg.resource.selectModals(r)
	if err != nil {
		return web.Fail(err)
	}
	modals := offered[field]
	if !modals.grant.TableSelect {
		return web.Abort(http.StatusForbidden)
	}
	at := slices.IndexFunc(pg.resource.inputs, func(input bind.Input) bool { return input.Field.Column == field })
	records := pg.resource.inputs[at].Records
	base := records.Offered(r, bind.OptionsQuery{
		Base:   modals.related.scoped(r),
		Record: strings.TrimSpace(r.URL.Query().Get("record")),
	})

	return pg.panel.selectTable(r, modals.related, base, records)
}

func (pg *resourcePages) relationFieldTable(r *web.Request) *web.Response {
	mp, err := pg.bindManager(r, recordEdit)
	if err != nil {
		return web.Fail(err)
	}

	return mp.fieldTable(r)
}

func (pg *resourcePages) relationLinkTable(r *web.Request) *web.Response {
	if r.PathValue("field") != linkedField {
		return web.Abort(http.StatusNotFound)
	}
	mp, err := pg.bindManager(r, recordEdit)
	if err != nil {
		return web.Fail(err)
	}
	action, err := mp.linking(r)
	if err != nil {
		return web.Fail(err)
	}
	if !action.Picker.TableSelect {
		return web.Abort(http.StatusNotFound)
	}
	related, err := pg.relatedOf(r, mp.manager)
	if err != nil {
		return web.Fail(err)
	}
	records := mp.resource.relation.pickers[action.Schema.Name]
	base := records.Offered(r, bind.OptionsQuery{Base: mp.resource.linkBase(r, action)})

	return pg.panel.selectTable(r, related, base, &records)
}

// The table of related that a relationship select opens to choose from: the page of the records of base that the
// request's query asks for, as the user may see them.
func (p *panel) selectTable(r *web.Request, related *resource, base rows.Rows, records *bind.Records) *web.Response {
	declared, err := related.declaredFor(r)
	if err != nil {
		return web.Fail(err)
	}
	declared.Form, declared.Infolist = schema.Form{Columns: grid.Columns(1)}, nil
	declared.Table = onlyChoosing(declared.Table)
	query := related.tableQuery(r)
	query.Group = nil
	delete(query.Filters, related.trash.filter)
	listing, err := related.index(r, base, query, 0)
	if err != nil {
		return web.Fail(err)
	}
	// The related resource is the panel's, of its users.
	pg := (&resourcePages{panel: p, resource: related}).reading()
	can := schema.RecordAbilities{}
	for _, row := range listing.Rows {
		key, err := related.routeKeyOf(row)
		if err != nil {
			return web.Fail(err)
		}
		if can[key], err = pg.abilities(r, row); err != nil {
			return web.Fail(err)
		}
	}
	if err := pg.imageURLs(r, &listing.Records, can); err != nil {
		return web.Fail(err)
	}
	declared.IconNodes = icons.Of(declared)

	return web.JSON(schema.SelectTable{
		Resource:        declared,
		Records:         listing.Records,
		Options:         records.Of(listing.Rows),
		Query:           query,
		RecordIconNodes: recordIconNodes(listing.CellIcons, nil),
	})
}

// Without what the list does beside finding a record: its actions, its groups, its rows' panels and its reloads. A
// record in the trash can't be chosen, so the filter that shows them goes too.
func onlyChoosing(table schema.Table) schema.Table {
	table.RecordActions, table.ToolbarActions, table.HeaderActions, table.EmptyStateActions = nil, nil, nil, nil
	table.Groups, table.DefaultGroup, table.Expansion = nil, nil, nil
	table.Importer, table.Exporter = nil, nil
	table.Live, table.PollingInterval, table.PollingToggle, table.Reorderable = nil, nil, nil, nil
	table.Filters = slices.DeleteFunc(slices.Clone(table.Filters), func(filter schema.Filter) bool { return filter.Component == "TrashedFilter" })

	return table
}
