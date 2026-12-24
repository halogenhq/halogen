<script module lang="ts">
    import { chunks } from '@/components/form/form-chunks';
    import { lazyPart } from '@/lib/lazy';

    const AiAccessContent = lazyPart(chunks.AiAccess, 'AiAccessContent');
</script>

<script lang="ts">
    import type { ContentComponent } from '@halogenhq/core';
    import { isHidden } from '@halogenhq/core/form-layout';
    import { untrack } from 'svelte';
    import { ActionsRow } from '@/components/fields/form-actions';
    import CalloutView from '@/components/layouts/callout.svelte';
    import { EmptyStateView, IconView, ImageView, TextView, UnorderedListView } from '@/components/layouts/content';
    import Suspense from '@/components/suspense.svelte';
    import { cn } from '@/lib/cn';
    import { useFormSelector } from '@/lib/use-form-store.svelte';
    import type { ItemProps } from './props';

    let { component, context, class: className, style }: ItemProps<ContentComponent> = $props();
    const store = untrack(() => context.store);
    const hidden = useFormSelector(store, () => isHidden(component, store, context.operation));
</script>

<div hidden={hidden.current} class={cn('min-w-0', className)} {style}>
    {#if component.component === 'Callout'}
        <CalloutView {component} />
    {:else if component.component === 'Actions'}
        <ActionsRow actions={component.actions} />
    {:else if component.component === 'EmptyState'}
        <EmptyStateView {component} />
    {:else if component.component === 'Text'}
        <TextView {component} />
    {:else if component.component === 'Icon'}
        <IconView {component} />
    {:else if component.component === 'Image'}
        <ImageView {component} />
    {:else if component.component === 'UnorderedList'}
        <UnorderedListView {component} />
    {:else}
        <Suspense><AiAccessContent /></Suspense>
    {/if}
</div>
