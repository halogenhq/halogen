<script lang="ts">
    import ChevronDownIcon from '@lucide/svelte/icons/chevron-down';
    import type { Snippet } from 'svelte';
    import { Button } from '@/components/patterns/button';
    import { Collapsible, CollapsibleContent, CollapsibleTrigger } from '@/components/ui/collapsible';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';

    let { collapsed, collapsible, children }: { collapsible: boolean; collapsed: boolean; children: Snippet } =
        $props();
    const t = useTranslator();
    // svelte-ignore state_referenced_locally
    let open = $state(!collapsed);

    const SURFACE = 'flex flex-col gap-2 rounded-md bg-muted p-3';
</script>

{#if !collapsible}
    <div class={SURFACE}>{@render children()}</div>
{:else}
    <Collapsible class="flex flex-col items-start gap-2" bind:open>
        <CollapsibleTrigger>
            {#snippet render({ props })}
                <Button class="-ms-2.75" type="button" variant="ghost" size="sm" {...props}>
                    {t(open ? 'table.panel.hide' : 'table.panel.show')}
                    <ChevronDownIcon
                        class={open ? 'rotate-180' : undefined}
                        aria-hidden="true"
                        data-icon="inline-end"
                    />
                </Button>
            {/snippet}
        </CollapsibleTrigger>
        <CollapsibleContent class={cn(SURFACE, 'w-full')}>{@render children()}</CollapsibleContent>
    </Collapsible>
{/if}
