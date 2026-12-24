<script module lang="ts">
    import { breadcrumbItems, type ResourcesRelatedProps, type SharedProps, type WithOnceProps } from '@halogenhq/core';
    import AppLayout from '@/layouts/app-layout.svelte';
    import type { PageLayout } from '@/types';

    type Props = WithOnceProps<ResourcesRelatedProps, 'resource'>;

    export const layout = (props: Props & SharedProps): PageLayout => [
        AppLayout,
        {
            title: props.title,
            breadcrumbs: breadcrumbItems(props.breadcrumbs),
            maxContentWidth: props.resource.maxContentWidth,
        },
    ];
</script>

<script lang="ts">
    import RelationManagerTable from '@/components/relation-managers/relation-manager-table.svelte';
    import SubNavigation from '@/components/sub-navigation.svelte';

    // One relation manager of the record on a page of its own, whose actions run under the manager's URL. The page's
    // title is the manager's label, so the table has none of its own.
    let { resource, record, relation, subNavigation }: Props = $props();
</script>

<SubNavigation items={subNavigation}>
    <RelationManagerTable name={relation.name} owner={resource} {record} readOnly={false} />
</SubNavigation>
