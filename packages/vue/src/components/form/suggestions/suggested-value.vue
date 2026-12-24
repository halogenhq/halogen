<script lang="ts">
import { valueChunk } from '@/components/form/form-chunks';
import { lazyPart } from '@/lib/lazy';

const FieldValue = lazyPart(valueChunk);
const AnswerText = lazyPart(() => import('@/components/entries/rich-text/answer-text.vue'));
</script>

<script setup lang="ts">
import { isBuiltin, isPresented, type FormField } from '@halogenhq/core';
import { computed } from 'vue';
import BrowserSuspense from '@/components/browser-suspense.vue';
import PartSuspense from '@/components/suspense.vue';

// The model wrote the value, and a record that it read may have told it what to write, so Markdown and rich text draw as
// its answers do, which loads nothing from another site, rather than as the field's own value.
const { component, value } = defineProps<{ component: FormField; value: unknown }>();
const text = computed(() => (typeof value === 'string' ? value : JSON.stringify(value)));
const presented = computed(() =>
    isBuiltin(component) && isPresented(component) ? { ...component, hiddenLabel: true } : undefined,
);
</script>

<template>
    <p v-if="!presented">{{ text }}</p>
    <BrowserSuspense v-else-if="presented.component === 'MarkdownEditor' || presented.component === 'RichEditor'">
        <AnswerText :source="text" />
    </BrowserSuspense>
    <PartSuspense v-else><FieldValue :component="presented" :value="value" /></PartSuspense>
</template>
