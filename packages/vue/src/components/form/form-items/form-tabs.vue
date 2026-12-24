<script lang="ts">
import { chunks } from '@/components/form/form-chunks';
import { lazyPart } from '@/lib/lazy';

const TabsLayout = lazyPart(chunks.Tabs);
</script>

<script setup lang="ts">
import type { BuiltinComponent, Component } from '@halogenhq/core';
import { tabCount } from '@halogenhq/core/form-layout';
import { computed } from 'vue';
import type { FormContext } from '@/components/form/form-field';
import PartSuspense from '@/components/suspense.vue';
import { useFormSelector } from '@/lib/use-form-store';
import LaidOut from './laid-out.vue';
import LayoutPlaceholder from './layout-placeholder.vue';
import { isTab, useFormParts } from './use-form-parts';

const { component, context } = defineProps<{
    component: Extract<BuiltinComponent, { component: 'Tabs' }>;
    context: FormContext;
}>();
const inner = computed(() => ((component.contained ?? true) ? { ...context, nested: true } : context));
const parts = useFormParts(
    () => component.children as Component[],
    isTab,
    () => context,
);
const counts = useFormSelector(context.store, (form) => parts.value.map(({ part }) => tabCount(part, form.values)));
const tabs = computed(() =>
    parts.value.map(({ part, errors }, index) => ({ tab: part, errors, count: counts.value[index] })),
);
</script>

<template>
    <PartSuspense>
        <TabsLayout :component="component" :tabs="tabs">
            <template #tab="{ tab }">
                <LaidOut :components="tab.children" :columns="tab.columns" :context="inner" />
            </template>
        </TabsLayout>
        <template #fallback><LayoutPlaceholder /></template>
    </PartSuspense>
</template>
