<script lang="ts">
    import type { ColorColumn, ResourceRecord } from '@halogenhq/core';
    import { colorsOf } from '@halogenhq/core/value-look';
    import CopyIcon from '@lucide/svelte/icons/copy';
    import { Placeholder } from '@/components/columns/placeholder';
    import { Button } from '@/components/patterns/button';
    import { copyText } from '@/lib/clipboard';
    import { useTranslator } from '@/lib/i18n';
    import ColorSwatches from './color-swatches.svelte';

    let { column, value }: { column: ColorColumn; value: unknown; record: ResourceRecord } = $props();
    const t = useTranslator();
    const colors = $derived(colorsOf(value));
</script>

{#if colors.length === 0}
    <Placeholder />
{:else}
    <span class="inline-flex items-center gap-1.5">
        <ColorSwatches {colors} wrap={column.wrap} />
        {#if column.copyable}
            <Button
                variant="ghost"
                size="icon-xs"
                aria-label={t('table.copy', { label: column.label })}
                onclick={() => copyText(colors.join(', '), t)}
            >
                <CopyIcon />
            </Button>
        {/if}
    </span>
{/if}
