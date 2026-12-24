<script setup lang="ts">
import { breadcrumbItems, type ResourcesRelatedProps, type SharedProps, type WithOnceProps } from '@halogenhq/core';
import RelationManagerTable from '@/components/relation-managers/relation-manager-table.vue';
import SubNavigation from '@/components/sub-navigation.vue';
import AppLayout from '@/layouts/app-layout.vue';
import type { PageLayout } from '@/types';

type Props = WithOnceProps<ResourcesRelatedProps, 'resource'>;

// One relation manager of the record on a page of its own, whose actions run under the manager's URL. The page's title
// is the manager's label, so the table has none of its own.
defineOptions({
    layout: (props: Props & SharedProps): PageLayout => [
        AppLayout,
        {
            title: props.title,
            breadcrumbs: breadcrumbItems(props.breadcrumbs),
            maxContentWidth: props.resource.maxContentWidth,
        },
    ],
});
const { resource, record, relation, subNavigation } = defineProps<Props>();
</script>

<template>
    <SubNavigation :items="subNavigation">
        <RelationManagerTable :name="relation.name" :owner="resource" :record="record" :read-only="false" />
    </SubNavigation>
</template>
