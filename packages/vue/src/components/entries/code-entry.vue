<script lang="ts">
import { EditorView } from '@codemirror/view';

const theme = EditorView.theme({
    '&': { backgroundColor: 'transparent', color: 'var(--color-foreground)' },
    '&.cm-focused': { outline: 'none' },
    '.cm-content': { fontFamily: 'var(--font-mono)', padding: '0.5rem 0' },
});
</script>

<script setup lang="ts">
import { cspNonce, type CodeEntry } from '@halogenhq/core';
import { json } from '@codemirror/lang-json';
import { EditorState } from '@codemirror/state';
import { minimalSetup } from 'codemirror';
import { computed, useTemplateRef, watchPostEffect } from 'vue';
import { codeHighlighting } from '@/lib/code-highlight';

// A text value shows as it is, and any other JSON indented. A chunk of its own, with the CodeMirror that the code
// editor runs.
const { component, value } = defineProps<{ component: CodeEntry; value: unknown }>();

const host = useTemplateRef('host');
const code = computed(() => {
    if (value === null || value === undefined) return '';
    return typeof value === 'string' ? value : JSON.stringify(value, null, 2);
});
const label = computed(() => component.label);
const isJson = computed(() => component.language === 'json');

watchPostEffect((onCleanup) => {
    if (!host.value) return;
    const view = new EditorView({
        parent: host.value,
        state: EditorState.create({
            doc: code.value,
            extensions: [
                minimalSetup,
                isJson.value ? json() : [],
                EditorView.lineWrapping,
                EditorView.editable.of(false),
                EditorState.readOnly.of(true),
                EditorView.cspNonce.of(cspNonce ?? ''),
                EditorView.contentAttributes.of({ 'aria-label': label.value }),
                theme,
                codeHighlighting,
            ],
        }),
    });
    onCleanup(() => view.destroy());
});
</script>

<template>
    <p v-if="!code" class="text-sm text-muted-foreground">{{ component.placeholder ?? '—' }}</p>
    <div v-else ref="host" dir="ltr" class="min-w-0 overflow-hidden rounded-lg border bg-muted/40 text-sm" />
</template>
