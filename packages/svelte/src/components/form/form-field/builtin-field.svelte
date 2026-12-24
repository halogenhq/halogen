<script lang="ts">
    import type { FieldSnapshot } from '@halogenhq/core';
    import BrowserSuspense from '@/components/browser-suspense.svelte';
    import Suspense from '@/components/suspense.svelte';
    import type { BuiltinControl, FormContext } from './context';
    import EditorPlaceholder from './editor-placeholder.svelte';
    import FieldControl from './field-control.svelte';
    import FieldPlaceholder from './field-placeholder.svelte';

    // Holds its place with its label while its control's chunk loads.
    let { component, field, context }: { component: BuiltinControl; field: FieldSnapshot; context: FormContext } =
        $props();
    const id = $derived((context.idPrefix ?? '') + component.name);
    const isEditor = $derived(
        context.operation !== 'view' &&
            (component.component === 'RichEditor' ||
                component.component === 'MarkdownEditor' ||
                component.component === 'CodeEditor'),
    );
</script>

{#if isEditor}
    <BrowserSuspense>
        <FieldControl {component} {field} {context} />
        {#snippet fallback()}<EditorPlaceholder {id} {component} />{/snippet}
    </BrowserSuspense>
{:else}
    <Suspense>
        <FieldControl {component} {field} {context} />
        {#snippet fallback()}<FieldPlaceholder {id} {component} />{/snippet}
    </Suspense>
{/if}
