<script setup lang="ts">
import type { Tab, Tabs as TabsComponent } from '@halogenhq/core';
import { computed } from 'vue';
import FormTabs from '@/components/layouts/tabs-set.vue';
import { SectionBody, SectionCard } from '@/components/patterns/section';

const { component } = defineProps<{
    component: TabsComponent;
    // `count` is how many items the relationship field of a `badgeCount` holds.
    tabs: { tab: Tab; errors: number; count?: number }[];
}>();
defineSlots<{ tab: (scope: { tab: Tab }) => unknown }>();
const contained = computed(() => component.contained ?? true);
</script>

<template>
    <SectionCard v-if="contained">
        <SectionBody>
            <FormTabs :component="component" :tabs="tabs" contained>
                <template #tab="scope"><slot name="tab" v-bind="scope" /></template>
            </FormTabs>
        </SectionBody>
    </SectionCard>
    <FormTabs v-else :component="component" :tabs="tabs">
        <template #tab="scope"><slot name="tab" v-bind="scope" /></template>
    </FormTabs>
</template>
