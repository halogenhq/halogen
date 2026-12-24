<script lang="ts">
    import ChevronRightIcon from '@lucide/svelte/icons/chevron-right';
    import { Button } from '@/components/patterns/button';
    import { cn } from '@/lib/cn';

    let {
        title,
        collapsible,
        collapsed,
        onToggle,
    }: { title: string; collapsible: boolean; collapsed: boolean; onToggle: () => void } = $props();
</script>

{#if !collapsible}
    <span class="font-medium">{title}</span>
{:else}
    <Button
        class="-ms-2.75"
        type="button"
        variant="ghost"
        size="sm"
        aria-expanded={!collapsed}
        onclick={() => onToggle()}
    >
        <ChevronRightIcon
            class={cn(
                'transition-transform duration-100 motion-reduce:transition-none',
                collapsed ? 'rtl:rotate-180' : 'rotate-90',
            )}
            aria-hidden="true"
        />
        <span class="font-medium">{title}</span>
    </Button>
{/if}
