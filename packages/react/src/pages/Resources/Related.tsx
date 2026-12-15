import { breadcrumbItems, type SharedProps, type ResourcesRelatedProps, type WithOnceProps } from '@halogenhq/core';
import { RelationManagerTable } from '@/components/relation-managers/relation-manager-table';
import { SubNavigation } from '@/components/sub-navigation';
import AppLayout from '@/layouts/app-layout';
import type { PageLayout } from '@/types';

type Props = WithOnceProps<ResourcesRelatedProps, 'resource'>;

// One relation manager of the record on a page of its own, whose actions run under the manager's URL. The page's title
// is the manager's label, so the table has none of its own.
export default function Related({ resource, record, relation, subNavigation }: Props) {
    return (
        <SubNavigation items={subNavigation}>
            <RelationManagerTable name={relation.name} owner={resource} record={record} readOnly={false} />
        </SubNavigation>
    );
}

Related.layout = (props: Props & SharedProps): PageLayout => [
    AppLayout,
    {
        title: props.title,
        breadcrumbs: breadcrumbItems(props.breadcrumbs),
        maxContentWidth: props.resource.maxContentWidth,
    },
];
