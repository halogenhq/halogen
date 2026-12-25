<script lang="ts">
import { isBuiltin, type BuiltinComponent, type Component } from '@halogenhq/core';

type Group = Extract<BuiltinComponent, { component: 'Group' }>;
type Tab = Extract<BuiltinComponent, { component: 'Tab' }>;

// A group that stacks its components without columns or a condition of its own.
function isColumn(component: Component): component is Group {
    return (
        isBuiltin(component) &&
        component.component === 'Group' &&
        !Object.values(component.columns ?? {}).some((count) => count > 1)
    );
}
</script>

<script setup lang="ts">
import { shownComponents, type LayoutComponent } from '@halogenhq/core';
import { flexColumn, flexItem } from '@halogenhq/core/form-layout';
import { gridColumns } from '@halogenhq/core/grid';
import { listCount, mainColumn } from '@halogenhq/core/page-cards';
import { computed } from 'vue';
import SectionLayout from '@/components/fields/section.vue';
import FieldsetLayout from '@/components/layouts/fieldset.vue';
import { FlexLayout } from '@/components/layouts/flex';
import TabsLayout from '@/components/layouts/tabs.vue';
import { cn } from '@/lib/cn';
import { ContextSlot, type InfolistContext } from './context';
import InfolistGrid from './infolist-grid.vue';
import InfolistItems from './infolist-items.vue';
import LazySection from './lazy-section.vue';

const { component, context } = defineProps<{ component: LayoutComponent; context: InfolistContext }>();

const ONE = gridColumns({});
const nested = computed((): InfolistContext => ({ ...context, nested: true }));
const inner = computed((): InfolistContext => ({ ...context, after: undefined }));

// Of what a section lists, beside its heading.
const count = computed(() => {
    if (component.component !== 'Section') return undefined;
    const lazy = component.lazy ? context.lazyEntries[component.lazy]?.values : undefined;
    return listCount(component.children, { ...context.values, ...lazy });
});

// `after` ends the main column.
const columns = computed(() => {
    if (component.component !== 'Flex') return [];
    const main = context.after && mainColumn([component], 'view');
    return shownComponents(component.children, 'view').map((child) => ({
        child,
        className: flexItem(component, child as { grow?: boolean | null }),
        after: child === main ? context.after : undefined,
    }));
});

const tabs = computed(() =>
    component.component === 'Tabs'
        ? (component.children as Component[])
              .filter((child): child is Tab => child.component === 'Tab')
              .map((tab) => ({ tab, errors: 0 }))
        : [],
);
const tabContext = computed((): InfolistContext => ({
    ...context,
    nested: context.nested || (component.component === 'Tabs' && (component.contained ?? true)),
}));
</script>

<template>
    <SectionLayout
        v-if="component.component === 'Section'"
        :component="component"
        :invalid="false"
        :nested="context.nested"
        :count="count"
    >
        <template v-if="context.headerAction" #recordAction="{ action }">
            <ContextSlot :draw="context.headerAction" :scope="action" />
        </template>
        <LazySection v-if="component.lazy" :section="component.lazy" :heading="component.heading" :context="nested">
            <template #default="{ loaded }">
                <InfolistGrid :components="component.children" :columns="component.columns" :context="loaded" />
            </template>
        </LazySection>
        <InfolistGrid v-else :components="component.children" :columns="component.columns" :context="nested" />
    </SectionLayout>
    <FlexLayout v-else-if="component.component === 'Flex'" :component="component">
        <template v-for="({ child, className, after }, index) in columns" :key="index">
            <div v-if="isColumn(child)" :class="cn(className, flexColumn(component))">
                <InfolistItems :components="child.children" :columns="ONE" fallback="full" :context="inner" />
                <ContextSlot v-if="after" :draw="after" />
            </div>
            <div v-else :class="cn(className, after && 'flex flex-col gap-3 sm:gap-5')">
                <InfolistGrid :components="[child]" is-own :context="inner" />
                <ContextSlot v-if="after" :draw="after" />
            </div>
        </template>
    </FlexLayout>
    <FieldsetLayout v-else-if="component.component === 'Fieldset'" :component="component">
        <InfolistGrid :components="component.children" :columns="component.columns" is-own :context="context" />
    </FieldsetLayout>
    <TabsLayout v-else-if="component.component === 'Tabs'" :component="component" :tabs="tabs">
        <template #tab="{ tab }">
            <InfolistGrid :components="tab.children" :columns="tab.columns" :context="tabContext" />
        </template>
    </TabsLayout>
    <!-- An infolist holds no fields, so fused ones show only what else the group holds. -->
    <InfolistGrid
        v-else-if="
            component.component === 'Grid' || component.component === 'Group' || component.component === 'FusedGroup'
        "
        :components="component.children"
        :columns="component.columns ?? undefined"
        is-own
        :context="context"
    />
    <!-- Only tabs and a wizard hold a tab and a step, and an infolist has no wizard, so one anywhere else shows its
        components as they are. -->
    <InfolistGrid
        v-else-if="component.component === 'Tab' || component.component === 'Step'"
        :components="component.children"
        :columns="component.columns"
        :context="context"
    />
    <!-- A date range shows nothing, as its pickers do. -->
    <InfolistGrid v-else :components="component.children" :context="context" />
</template>
