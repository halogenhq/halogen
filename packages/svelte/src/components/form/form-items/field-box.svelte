<script module lang="ts">
    import { lazyPart } from '@/lib/lazy';

    // The assistant's suggestion for a field, which only a form that got one loads.
    const FieldSuggestion = lazyPart(
        () => import('@/components/form/suggestions/field-suggestion.svelte'),
        'FieldSuggestion',
    );
</script>

<script lang="ts">
    import type { FieldState, FormField } from '@halogenhq/core';
    import { untrack, type Snippet } from 'svelte';
    import { inlineLabel } from '@/components/form/form-field';
    import Suspense from '@/components/suspense.svelte';
    import { cn } from '@/lib/cn';
    import { useFormSelector } from '@/lib/use-form-store.svelte';
    import type { ItemProps } from './props';

    let {
        component,
        state: shown,
        error,
        context,
        class: className,
        style,
        children,
    }: ItemProps<FormField> & { state: FieldState; error?: string; children: Snippet } = $props();
    const store = untrack(() => context.store);
    const suggested = useFormSelector(store, () => !!store.getField(component.name).suggestion);
    const link = $derived(context.labelLinks?.[component.name]);
</script>

<div
    hidden={shown.hidden}
    data-halogen-field={component.component}
    data-halogen-state={error ? 'invalid' : 'valid'}
    class={cn('min-w-0', link && 'relative', inlineLabel(component, context), className)}
    {style}
>
    {@render children()}
    {#if link}<span class="absolute end-0 top-0 flex h-5 items-center">{@render link()}</span>{/if}
    {#if suggested.current}
        <Suspense>
            <FieldSuggestion id={(context.idPrefix ?? '') + component.name} {store} {component} />
        </Suspense>
    {/if}
</div>
