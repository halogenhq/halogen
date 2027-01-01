use super::pages::{list_query, offer_related, table_schema, without_actions};
use super::{IndexRecords, Narrowing};
use crate::panel::AnyPanel;
use crate::schema::{self, SelectTable};
use crate::{PanelUser, Resource, icon_nodes};

/// The table of `resource`, the related one, that a relationship select opens to choose from: the
/// page of `query_string` of the records that `narrowing` keeps, as `user` may see them.
pub(crate) async fn select_table<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    resource: &dyn Resource<U>,
    narrowing: Narrowing,
    query_string: &str,
) -> laravel::Result<SelectTable> {
    if let Some(message) = panel.refused_offer(resource).await? {
        return Err(laravel::abort_with(402, message));
    }
    let mut table = table_schema(resource, Some(user)).await?;
    offer_related(panel, user, resource, &mut table).await?;
    only_choosing(&mut table);
    let query = list_query(resource, Some(user), &table, query_string).await?;
    let IndexRecords {
        records,
        record_icon_nodes,
        options,
        ..
    } = resource.reads().index(Some(user), query.clone(), narrowing).await?;
    let declared = resource.schema().declared();
    let mut schema = schema::Resource {
        slug: declared.slug,
        model_label: declared.model_label,
        plural_model_label: declared.plural_model_label,
        navigation_label: declared.navigation_label,
        record_route_key_name: declared.record_route_key_name,
        record_title_attribute: declared.record_title_attribute,
        table,
        ..schema::Resource::default()
    };
    schema.icon_nodes = icon_nodes::of(&schema);
    Ok(SelectTable {
        resource: schema,
        records,
        options,
        query: serde_json::from_value(serde_json::to_value(query)?)?,
        record_icon_nodes,
    })
}

// What the list does beside finding a record: its actions, its groups, its rows' panels and its reloads. A record in the
// trash can't be chosen, so the filter that shows them goes too.
fn only_choosing(table: &mut schema::Table) {
    without_actions(table);
    table.filters.retain(|filter| filter.component != "TrashedFilter");
    table.board = None;
    table.calendar = None;
    table.planner = None;
    table.groups.clear();
    table.default_group = None;
    table.expansion = None;
    table.importer = None;
    table.exporter = None;
    table.live = None;
    table.polling_interval = None;
    table.polling_toggle = false;
    table.reorderable = false;
    table.tree = None;
}

#[cfg(test)]
mod tests {
    use serde_json::Map;

    use super::*;

    #[test]
    fn a_selects_table_keeps_what_finds_a_record_alone() {
        let filter = |component: &str, name: &str| schema::Filter {
            component: component.to_owned(),
            name: name.to_owned(),
            label: name.to_owned(),
            props: Map::new(),
        };
        let mut table = schema::Table {
            searchable: true,
            reorderable: true,
            tree: Some(schema::TableTree::default()),
            polling_interval: Some(30_000),
            record_actions: vec![schema::Action::default().into()],
            filters: vec![filter("TrashedFilter", "trashed"), filter("SelectFilter", "status")],
            ..schema::Table::default()
        };
        only_choosing(&mut table);
        let expected = schema::Table {
            searchable: true,
            filters: vec![filter("SelectFilter", "status")],
            ..schema::Table::default()
        };
        assert_eq!(table, expected);
    }
}
