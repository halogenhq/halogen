<script lang="ts">
    import { colorClass } from '@halogenhq/core';
    import { forValue } from '@/components/columns/color';
    import Icon from '@/components/icon.svelte';
    import StatusBadge from '@/components/patterns/status-badge.svelte';
    import FormattedText from './formatted-text.svelte';
    import type { TextFormat } from './text';

    let { format, item, last }: { format: TextFormat; item: unknown; last?: boolean } = $props();
    const tone = $derived(forValue(format.colors, item)?.color ?? format.color ?? undefined);
    const textClass = $derived.by(() => {
        if (tone) return colorClass(tone, 'text');
        return format.numeric && Number(item) === 0 ? 'text-muted-foreground' : undefined;
    });
    const badgeIcon = $derived(format.badgeIcon);
    // One expression, since the server's two that are both empty would leave no text for the browser to take over.
    const end = $derived(`${format.suffix ?? ''}${last ? '' : ', '}`);
</script>

{#snippet icon()}
    {#if badgeIcon}<Icon name={badgeIcon} aria-hidden="true" data-icon="inline-start" />{/if}
{/snippet}

{#if format.badge}
    <StatusBadge color={tone ?? 'gray'} {icon}>
        {format.prefix}<FormattedText {format} {item} />{format.suffix}
    </StatusBadge>
{:else}
    <span class={textClass}>{format.prefix}<FormattedText {format} {item} />{end}</span>
{/if}
