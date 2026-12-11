import { breadcrumbItems, type SharedProps, type ResourcesRelatedProps, type WithOnceProps } from '@halogenhq/core';
import { RelationManagerTable } from '@/components/relation-managers/relation-manager-table';
import { SubNavigation } from '@/components/sub-navigation';
import type { LayoutProps } from '@/types';

type Props = WithOnceProps<ResourcesRelatedProps, 'resource'>;

/**
 * A record's page of its related records: one relation manager of the record on a page of its own, beside the record's
 * sub-navigation, as Filament's `ManageRelatedRecords` page shows it. Its table, its header's actions and its rows'
 * actions run as the manager's do in a tab of the edit page, under the manager's URL, and each write reloads the table
 * alone. The page's title is the manager's label, which its heading already shows, so the table has none of its own.
 */
export default function Related({ resource, record, relation, subNavigation }: Props) {
    return (
        <SubNavigation items={subNavigation}>
            <RelationManagerTable name={relation.name} owner={resource} record={record} readOnly={false} />
        </SubNavigation>
    );
}

Related.layout = (props: Props & SharedProps): LayoutProps => ({
    title: props.title,
    breadcrumbs: breadcrumbItems(props.breadcrumbs),
    maxContentWidth: props.resource.maxContentWidth,
});
