<script lang="ts">
    import ChevronRightIcon from '@lucide/svelte/icons/chevron-right';
    import type { ComponentProps } from 'svelte';
    import { CollapsibleTrigger } from '@/components/ui/collapsible';
    import { cn } from '@/lib/cn';
    import TraceIcon from './trace-icon.svelte';

    let { class: className, children: content, ...props }: ComponentProps<typeof CollapsibleTrigger> = $props();
</script>

<CollapsibleTrigger
    data-slot="trace-collapsible-trigger"
    class={cn(
        'group/trace-collapsible-trigger flex w-fit max-w-full min-w-0 cursor-pointer items-center gap-1 rounded-md text-start text-muted-foreground transition-colors outline-none hover:text-foreground focus-visible:ring-3 focus-visible:ring-ring/50 has-[[data-status=error]]:text-destructive',
        className,
    )}
    {...props}
>
    {#snippet children(state)}
        {@render content?.(state)}
        <TraceIcon class="transition-transform group-aria-expanded/trace-collapsible-trigger:rotate-90">
            <ChevronRightIcon />
        </TraceIcon>
    {/snippet}
</CollapsibleTrigger>
