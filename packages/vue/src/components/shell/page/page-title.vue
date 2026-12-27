<script setup lang="ts">
import { recordCrumb, type BreadcrumbItem, type SubNavigationItem } from '@halogenhq/core';
import { computed, type VNode } from 'vue';
import { PageHeader } from '@/components/patterns/page-header';
import { RenderHook, useRenderHook } from '@/components/render-hook';
import { usePanel } from '@/lib/panel-context';
import ContentBreadcrumbs from './content-breadcrumbs.vue';
import GuardedPart from './guarded-part.vue';
import PageActions from './page-actions.vue';

// The page's header, with what the page gives the layout for it.
const {
    title,
    heading,
    description,
    breadcrumbs,
    tabs,
    actions,
    filters,
    place,
    resetKey,
    headingProps,
    hasBreadcrumbs,
} = defineProps<{
    title: string;
    heading?: string;
    description?: string | VNode;
    breadcrumbs: BreadcrumbItem[];
    tabs?: SubNavigationItem[];
    actions?: VNode;
    filters?: VNode;
    // Where the actions are: beside the title, in a phone's bar, which leaves their room as the page scrolls so that
    // the page doesn't move, or in a dock of a phone's window that leaves none.
    place: 'header' | 'bar' | 'dock';
    resetKey: string;
    headingProps: Record<string, unknown>;
    // Without a top bar that has them.
    hasBreadcrumbs: boolean;
}>();
const panel = usePanel();
const actionsBefore = useRenderHook('pageHeaderActionsBefore');
const actionsAfter = useRenderHook('pageHeaderActionsAfter');
const hasActions = computed(() => !!actions || actionsBefore.value.length > 0 || actionsAfter.value.length > 0);
// Named above the heading below `sm`, where no breadcrumbs name it.
const record = computed(() => (panel.value.withoutBreadcrumbs ? undefined : recordCrumb(breadcrumbs, tabs)));
</script>

<template>
    <PageHeader data-halogen-page-header="" :title="heading ?? title" :heading-props="headingProps">
        <template v-if="hasBreadcrumbs" #breadcrumbs>
            <ContentBreadcrumbs :title="title" :breadcrumbs="breadcrumbs" :tabs="tabs" />
        </template>
        <template #beforeHeading>
            <p
                v-if="record && !title.includes(record.title)"
                class="line-clamp-2 text-sm wrap-break-word text-muted-foreground sm:hidden print:block"
            >
                {{ record.title }}
            </p>
            <RenderHook hook="pageHeaderHeadingBefore" />
        </template>
        <template v-if="description" #description>
            <template v-if="typeof description === 'string'">{{ description }}</template>
            <component :is="description" v-else />
        </template>
        <template v-if="hasActions && place !== 'dock'" #actions>
            <PageActions v-if="place === 'header'" :actions="actions" :reset-key="resetKey" />
            <div v-else class="h-9 pointer-coarse:h-11" />
        </template>
        <template v-if="filters" #filters><GuardedPart :part="filters" :reset-key="resetKey" /></template>
        <template #afterHeading><RenderHook hook="pageHeaderHeadingAfter" /></template>
    </PageHeader>
</template>
