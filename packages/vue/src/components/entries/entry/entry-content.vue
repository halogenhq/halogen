<script lang="ts">
import { lazyPart } from '@/lib/lazy';

// Loaded on the first page that shows code, since it brings CodeMirror.
const CodeEntryContent = lazyPart(() => import('@/components/entries/code-entry.vue'));
</script>

<script setup lang="ts">
import { inCurrency, isCustomEntry, ownCurrency, type CustomEntry, type EntryComponent } from '@halogenhq/core';
import { computed } from 'vue';
import BrowserSuspense from '@/components/browser-suspense.vue';
import ColorEntryContent from '@/components/entries/color-entry.vue';
import FileEntryContent from '@/components/entries/file-entry.vue';
import IconEntryContent from '@/components/entries/icon-entry.vue';
import ImageEntryContent from '@/components/entries/image-entry.vue';
import KeyValueEntryContent from '@/components/entries/key-value-entry.vue';
import ProgressEntryContent from '@/components/entries/progress-entry.vue';
import { RepeatableEntryContent, type EntrySchema } from '@/components/entries/repeatable-entry';
import SparklineEntryContent from '@/components/entries/sparkline-entry.vue';
import { TextEntryContent } from '@/components/entries/text-entry';
import HostComponent from '@/components/host-component.vue';
import { Skeleton } from '@/components/ui/skeleton';

const { component, value, values, nested, linked } = defineProps<{
    component: EntryComponent | CustomEntry;
    value: unknown;
    values?: Readonly<Record<string, unknown>>;
    nested?: boolean;
    linked: boolean;
}>();
defineSlots<{ schema?: (scope: EntrySchema) => unknown }>();

const custom = computed(() => (isCustomEntry(component) ? component : null));
const builtin = computed(() => (isCustomEntry(component) ? null : component));
</script>

<template>
    <HostComponent v-if="custom" :name="custom.component" :props="{ component: custom, props: custom.props, value }" />
    <template v-else-if="builtin">
        <TextEntryContent
            v-if="builtin.component === 'TextEntry'"
            :component="inCurrency(builtin, ownCurrency(values, builtin.name))"
            :value="value"
            :linked="linked"
        />
        <IconEntryContent v-else-if="builtin.component === 'IconEntry'" :component="builtin" :value="value" />
        <KeyValueEntryContent v-else-if="builtin.component === 'KeyValueEntry'" :component="builtin" :value="value" />
        <FileEntryContent v-else-if="builtin.component === 'FileEntry'" :component="builtin" :value="value" />
        <ImageEntryContent v-else-if="builtin.component === 'ImageEntry'" :component="builtin" :value="value" />
        <ColorEntryContent v-else-if="builtin.component === 'ColorEntry'" :component="builtin" :value="value" />
        <ProgressEntryContent
            v-else-if="builtin.component === 'ProgressEntry'"
            :component="builtin"
            :value="value"
            :values="values"
        />
        <SparklineEntryContent v-else-if="builtin.component === 'SparklineEntry'" :component="builtin" :value="value" />
        <BrowserSuspense v-else-if="builtin.component === 'CodeEntry'">
            <CodeEntryContent :component="builtin" :value="value" />
            <template #fallback><Skeleton aria-hidden="true" class="h-16 w-full" /></template>
        </BrowserSuspense>
        <RepeatableEntryContent
            v-else-if="builtin.component === 'RepeatableEntry' && $slots.schema"
            :component="builtin"
            :value="value"
            :nested="nested"
        >
            <template #schema="scope"><slot name="schema" v-bind="scope" /></template>
        </RepeatableEntryContent>
    </template>
</template>
