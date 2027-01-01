<script module lang="ts">
    import { chunks } from '@/components/form/form-chunks';
    import { lazyPart } from '@/lib/lazy';

    const EntryView = lazyPart(chunks.entry, 'EntryView');
</script>

<script lang="ts">
    import { entryValue, type CustomEntry, type EntryComponent } from '@halogenhq/core';
    import { untrack } from 'svelte';
    import Suspense from '@/components/suspense.svelte';
    import { Skeleton } from '@/components/ui/skeleton';
    import { cn } from '@/lib/cn';
    import { useFormSelector } from '@/lib/use-form-store.svelte';
    import type { ItemProps } from './props';

    let { component, context, class: className, style }: ItemProps<EntryComponent | CustomEntry> = $props();
    const record = useFormSelector(
        untrack(() => context.store),
        (form) => form.record,
    );
</script>

<div class={cn('min-w-0', className)} {style}>
    <Suspense>
        <EntryView
            {component}
            value={entryValue(record.current, component)}
            values={record.current}
            url={context.entryUrls[component.name]}
            idPrefix={context.idPrefix}
        />
        {#snippet fallback()}<Skeleton class="h-8" />{/snippet}
    </Suspense>
</div>
