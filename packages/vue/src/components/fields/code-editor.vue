<script lang="ts">
import { EditorState, type Extension } from '@codemirror/state';
import { EditorView } from '@codemirror/view';

function editable(readOnly: boolean): Extension {
    return [EditorView.editable.of(!readOnly), EditorState.readOnly.of(readOnly)];
}

const theme = EditorView.theme({
    '&': { backgroundColor: 'transparent', color: 'var(--color-foreground)' },
    '&.cm-focused': { outline: 'none' },
    '.cm-content': { fontFamily: 'var(--font-mono)', minHeight: '8rem', padding: '0.5rem 0' },
    '.cm-gutters': {
        backgroundColor: 'transparent',
        color: 'var(--color-muted-foreground)',
        borderInlineEnd: '1px solid var(--color-border)',
        fontFamily: 'var(--font-mono)',
    },
    '.cm-cursor': { borderLeftColor: 'var(--color-foreground)' },
});
</script>

<script setup lang="ts">
import { json } from '@codemirror/lang-json';
import { Compartment } from '@codemirror/state';
import { lineNumbers } from '@codemirror/view';
import { cspNonce, errorId, type CodeEditor } from '@halogenhq/core';
import { minimalSetup } from 'codemirror';
import { computed, onBeforeUnmount, onMounted, useTemplateRef, watch } from 'vue';
import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
import type { ControlEmits, ControlProps } from '@/components/fields/props';
import { Field, FieldError } from '@/components/ui/field';
import { InputGroup } from '@/components/ui/input-group';
import { codeHighlighting } from '@/lib/code-highlight';

// The server shows a JSON column's value as indented text, and parses the text back.
const { component, value, id, ariaDescribedBy, error, disabled } = defineProps<ControlProps<CodeEditor>>();
const emit = defineEmits<ControlEmits>();
const text = computed(() => (typeof value === 'string' ? value : ''));
const host = useTemplateRef('host');
const access = new Compartment();
const attributes = new Compartment();
const allowed = computed(() => editable(disabled || !!component.readOnly));
const named = computed(() =>
    EditorView.contentAttributes.of({
        id,
        // The group draws the focus and the invalid ring of the control in this slot.
        'data-slot': 'input-group-control',
        'aria-label': component.label,
        ...(ariaDescribedBy && { 'aria-describedby': ariaDescribedBy }),
        ...(error && { 'aria-invalid': 'true' }),
    }),
);

// The editor is built once, and the watchers below follow the props that change.
let view: EditorView | undefined;
onMounted(() => {
    view = new EditorView({
        parent: host.value!,
        state: EditorState.create({
            doc: text.value,
            extensions: [
                minimalSetup,
                lineNumbers(),
                component.language === 'json' ? json() : [],
                EditorView.lineWrapping,
                EditorView.cspNonce.of(cspNonce ?? ''),
                attributes.of(named.value),
                access.of(allowed.value),
                EditorView.updateListener.of((update) => {
                    if (!update.docChanged) return;
                    const code = update.state.doc.toString();
                    emit('change', code === '' && component.nullable ? null : code);
                }),
                EditorView.domEventHandlers({ blur: () => emit('blur') }),
                theme,
                codeHighlighting,
            ],
        }),
    });
});
onBeforeUnmount(() => view?.destroy());

// A value that the editor didn't write, such as a reset one, replaces its text.
watch(text, (next) => {
    if (view && view.state.doc.toString() !== next) {
        view.dispatch({ changes: { from: 0, to: view.state.doc.length, insert: next } });
    }
});
watch([allowed, named], ([allows, names]) =>
    view?.dispatch({ effects: [access.reconfigure(allows), attributes.reconfigure(names)] }),
);
</script>

<template>
    <Field :data-invalid="!!error" :data-disabled="disabled || undefined">
        <FieldHeading :id="id" :component="component" />
        <InputGroup :aria-disabled="disabled || undefined" :class="disabled ? 'h-auto opacity-50' : 'h-auto'">
            <div ref="host" class="min-h-32 w-full min-w-0 text-sm" />
        </InputGroup>
        <FieldHelperText :id="id" :component="component" :value="value" />
        <FieldError :id="errorId(id)">{{ error }}</FieldError>
    </Field>
</template>
