<script module lang="ts">
    // In pixels.
    const SIZE = 40;
</script>

<script lang="ts">
    import type { ImageColumn, ResourceRecord } from '@halogenhq/core';
    import { imagesOf } from '@halogenhq/core/files';
    import { awaitsLazyState } from '@halogenhq/core/table';
    import ImageIcon from '@lucide/svelte/icons/image';
    import { LazyPlaceholder } from '@/components/columns/placeholder';
    import { useTranslator } from '@/lib/i18n';
    import { styleOf } from '@/lib/style';
    import IconBox from './icon-box.svelte';
    import ImageValue from './image-value.svelte';

    let { column, value, record }: { column: ImageColumn; value: unknown; record: ResourceRecord } = $props();
    const t = useTranslator();

    // The room of an image, so that the rows and the column keep their size without one.
    const box = $derived.by(() => {
        const height = column.size ?? SIZE;
        return styleOf({ height: `${height}px`, width: `${column.imageWidth ?? height}px` });
    });
</script>

{#if awaitsLazyState(column, record)}
    <LazyPlaceholder label={column.label} {box} />
{:else if column.defaultUrl || imagesOf(value).length > 0}
    <ImageValue format={column} {value} size={SIZE} />
{:else}
    <IconBox icon={ImageIcon} text={t('values.no_image')} circular={column.circular} style={box} />
{/if}
