<script lang="ts">
    import { colorClass, isPanelUrl, type Action, type MenuItem } from '@halogenhq/core';
    import { Link } from '@inertiajs/svelte';
    import Icon from '@/components/icon.svelte';
    import { DropdownMenuItem } from '@/components/ui/dropdown-menu';
    import { usePanel } from '@/lib/panel-context.svelte';

    let { item, onRun }: { item: MenuItem; onRun: (action: Action) => void } = $props();
    const panel = usePanel();
    const isDestructive = $derived(item.color === 'danger');
    const url = $derived(item.url ?? '');
</script>

{#snippet content()}
    {#if item.icon}<Icon name={item.icon} />{/if}
    {item.label}
{/snippet}

{#snippet link({ props }: { props: Record<string, unknown> })}
    {#if item.openUrlInNewTab}
        <a {...props} href={url} target="_blank" rel="noopener noreferrer">{@render content()}</a>
    {:else if isPanelUrl(url, panel.current.path)}
        <Link {...props} href={url}>{@render content()}</Link>
    {:else}
        <a {...props} href={url}>{@render content()}</a>
    {/if}
{/snippet}

<DropdownMenuItem
    variant={isDestructive ? 'destructive' : undefined}
    class={item.color && !isDestructive ? colorClass(item.color, 'text') : undefined}
    onclick={() => item.action && onRun(item.action)}
    render={item.action ? undefined : link}
>
    {@render content()}
</DropdownMenuItem>
