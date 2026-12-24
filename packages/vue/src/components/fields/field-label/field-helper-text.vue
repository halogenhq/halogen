<script setup lang="ts">
import { descriptionId, type FieldBase } from '@halogenhq/core';
import type { FormDataConvertible } from '@inertiajs/core';
import { computed } from 'vue';
import { FieldDescription } from '@/components/ui/field';
import CharacterCount from './character-count.vue';
import { hasHelperText } from './context';
import LabelSlot from './label-slot.vue';
import NoteHtml from './note-html.vue';

// Under the id that `descriptionId` gives, so that the control is described by it. The character count ends its row.
const { component } = defineProps<{
    component: FieldBase & { maxLength?: number | null };
    id: string;
    value?: FormDataConvertible;
}>();
const hasHelper = computed(() => hasHelperText(component));
const counts = computed(() => hasHelper.value && component.belowContent?.some(({ type }) => type === 'characterCount'));
const below = computed(() =>
    (component.belowContent ?? []).filter(({ type }) => !hasHelper.value || type !== 'characterCount'),
);
</script>

<template>
    <div v-if="counts" class="flex items-baseline gap-3 text-sm text-muted-foreground">
        <FieldDescription :id="descriptionId(id)" data-field-note="" class="min-w-0 flex-1">
            <NoteHtml v-if="component.helperTextHtml" :html="component.helperTextHtml" />
            <template v-else>{{ component.helperText }}</template>
        </FieldDescription>
        <CharacterCount :value="value" :max="component.maxLength" />
    </div>
    <FieldDescription v-else-if="hasHelper" :id="descriptionId(id)" data-field-note="" class="min-w-0 flex-1">
        <NoteHtml v-if="component.helperTextHtml" :html="component.helperTextHtml" />
        <template v-else>{{ component.helperText }}</template>
    </FieldDescription>
    <div v-if="below.length > 0" class="flex flex-wrap items-center gap-x-3 gap-y-1 text-sm text-muted-foreground">
        <template v-for="(content, index) in below" :key="index">
            <CharacterCount v-if="content.type === 'characterCount'" :value="value" :max="component.maxLength" />
            <LabelSlot v-else :content="content" />
        </template>
    </div>
</template>
