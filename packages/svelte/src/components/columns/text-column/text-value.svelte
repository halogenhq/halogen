<script lang="ts">
    import { colorClass } from '@halogenhq/core';
    import { forValue } from '@halogenhq/core/table';
    import type { TextFormat } from '@halogenhq/core/value-look';
    import Icon from '@/components/icon.svelte';
    import StatusBadge from '@/components/patterns/status-badge.svelte';
    import FormattedText from './formatted-text.svelte';

    let { format, item, last }: { format: TextFormat; item: unknown; last?: boolean } = $props();
    const tone = $derived(forValue(format.colors, item)?.color ?? format.color ?? undefined);
    const textClass = $derived.by(() => {
        if (tone) return colorClass(tone, 'text');
        return format.numeric && Number(item) === 0 ? 'text-muted-foreground' : undefined;
    });
    const badgeIcon = $derived(format.badgeIcon);
</script>

{#snippet icon()}
    {#if badgeIcon}<Icon name={badgeIcon} aria-hidden="true" data-icon="inline-start" />{/if}
{/snippet}

{#if format.badge}
    <StatusBadge color={tone ?? 'gray'} {icon}>
        {format.prefix}<FormattedText {format} {item} />{format.suffix}
    </StatusBadge>
{:else}
    <!-- A value keeps its own direction on a page that reads the other way. -->
    <bdi class={textClass}>{format.prefix}<FormattedText {format} {item} />{format.suffix}</bdi>{last ? '' : ', '}
{/if}
