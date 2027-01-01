<script lang="ts">
import { type OptionLabel, type PresentedField } from '@halogenhq/core';
import { entryOf } from '@halogenhq/core/value-look';
import { lazyPart } from '@/lib/lazy';

// Loaded on the first View page that shows Markdown or rich text, since it brings marked and DOMPurify.
const RichText = lazyPart(() => import('@/components/entries/rich-text/rich-text.vue'));
</script>

<script setup lang="ts">
import { editorUrl } from '@halogenhq/core/rich-content';
import { computed } from 'vue';
import BrowserSuspense from '@/components/browser-suspense.vue';
import { EntryView } from '@/components/entries/entry';
import { Skeleton } from '@/components/ui/skeleton';

// A View page without an infolist shows its form's fields this way, with no control, hint, placeholder or toolbar.
// `optionLabel` names what a relationship field chose.
const { component, value, optionLabel, resourceUrl, recordKey, idPrefix } = defineProps<{
    component: PresentedField;
    value: unknown;
    optionLabel?: OptionLabel;
    // Of the resource whose form holds the field, which previews an editor's custom blocks.
    resourceUrl?: string;
    recordKey?: string;
    idPrefix?: string;
}>();

const shown = computed(() => entryOf(component, value, optionLabel));
const editor = computed(() => {
    if (component.component !== 'MarkdownEditor' && component.component !== 'RichEditor') return null;
    return {
        source: typeof value === 'string' ? value : '',
        markdown: component.component === 'MarkdownEditor',
        blocksUrl:
            resourceUrl && 'customBlocks' in component && component.customBlocks?.length
                ? editorUrl(resourceUrl, component.name, recordKey)
                : undefined,
    };
});
</script>

<template>
    <BrowserSuspense v-if="editor">
        <RichText v-slot="{ html }" v-bind="editor">
            <EntryView :component="shown.component" :value="html || null" :id-prefix="idPrefix" />
        </RichText>
        <template #fallback><Skeleton aria-hidden="true" class="h-16 w-full" /></template>
    </BrowserSuspense>
    <EntryView v-else v-bind="shown" :id-prefix="idPrefix" />
</template>
