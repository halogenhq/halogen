<script lang="ts">
    import type { ComponentProps } from 'svelte';
    import { CollapsibleContent } from '@/components/ui/collapsible';
    import { cn } from '@/lib/cn';

    let { class: className, children: content, ...props }: ComponentProps<typeof CollapsibleContent> = $props();
</script>

<CollapsibleContent
    data-slot="trace-collapsible-content"
    class="h-(--collapsible-panel-height) min-w-0 overflow-hidden transition-[height] duration-200 data-ending-style:h-0 data-starting-style:h-0"
    {...props}
>
    {#snippet children(state)}
        <div
            data-slot="trace-collapsible-content-inner"
            class={cn(
                'mt-2 mb-1 ms-[calc(--spacing(2)-1px)] min-w-0 border-s pe-1 ps-4 leading-relaxed wrap-break-word text-muted-foreground',
                className,
            )}
        >
            {@render content?.(state)}
        </div>
    {/snippet}
</CollapsibleContent>
