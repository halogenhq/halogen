<script lang="ts">
    import { watchStuck } from '@halogenhq/core';
    import type { Snippet } from 'svelte';
    import { Card } from '@/components/ui/card';
    import { cn } from '@/lib/cn';

    // The buttons come main one first, which the end of the window's bar shows on a phone, where it takes the room that
    // the others leave. The order of the focus, and the button that Enter in a field presses, stay the same.
    let { class: className, children }: { class?: string; children: Snippet } = $props();
</script>

<div data-sticky-action-bar="" class="group/bar sticky-action-bar" {@attach (bar: HTMLElement) => watchStuck(bar)}>
    <Card
        size="sm"
        class={cn(
            'flex-row flex-wrap items-center gap-2 overflow-visible px-(--card-spacing) group-data-stuck/bar:shadow-lg max-sm:flex-row-reverse max-sm:rounded-none max-sm:bg-transparent max-sm:p-0 max-sm:shadow-none! max-sm:ring-0 max-sm:*:data-[slot=button]:grow max-sm:*:data-[slot=button]:first:grow-999',
            className,
        )}
    >
        {@render children()}
    </Card>
</div>
