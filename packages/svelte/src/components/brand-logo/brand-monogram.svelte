<script lang="ts">
    import { type Panel, initials } from '@halogenhq/core';
    import { cn } from '@/lib/cn';

    // Hidden from assistive technology, as the name beside it says what its initials do.
    let { panel, class: className }: { panel: Panel; class?: string } = $props();
</script>

<span
    aria-hidden="true"
    class={cn(
        'grid size-6 shrink-0 place-items-center rounded-lg bg-foreground text-xs font-semibold tracking-tight text-card',
        className,
    )}
>
    {initials(panel.brandName)}
</span>
