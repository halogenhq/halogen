<script module lang="ts">
    import { chunks } from '@/components/form/form-chunks';
    import { lazyPart } from '@/lib/lazy';

    const RepeaterField = lazyPart(chunks.Repeater, 'RepeaterField');
    const BuilderField = lazyPart(chunks.Builder, 'BuilderField');
</script>

<script lang="ts">
    import type { FieldState } from '@halogenhq/core';
    import { isControlDisabled } from '@halogenhq/core/form-control';
    import Suspense from '@/components/suspense.svelte';
    import type { FormContext, ListComponent } from './context';
    import FieldPlaceholder from './field-placeholder.svelte';

    // Each item follows its own values, so the list draws again only as its items come, go or move.
    let {
        component,
        state: shown,
        error,
        context,
    }: { component: ListComponent; state: FieldState; error?: string; context: FormContext } = $props();
    const id = $derived((context.idPrefix ?? '') + component.name);
    const disabled = $derived(isControlDisabled(component, shown, context.operation, true));
</script>

<Suspense>
    {#if component.component === 'Repeater'}
        <RepeaterField {id} {component} {context} {error} {disabled} />
    {:else}
        <BuilderField {id} {component} {context} {error} {disabled} />
    {/if}
    {#snippet fallback()}<FieldPlaceholder {id} {component} />{/snippet}
</Suspense>
