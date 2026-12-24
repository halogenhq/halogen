<script module lang="ts">
    // In pixels.
    const SIZE = 40;
</script>

<script lang="ts">
    import type { ImageColumn, ResourceRecord } from '@halogenhq/core';
    import { imagesOf } from '@halogenhq/core/files';
    import ImageIcon from '@lucide/svelte/icons/image';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';
    import ImageValue from './image-value.svelte';

    let { column, value }: { column: ImageColumn; value: unknown; record: ResourceRecord } = $props();
    const t = useTranslator();
</script>

{#if column.defaultUrl || imagesOf(value).length > 0}
    <ImageValue format={column} {value} size={SIZE} />
{:else}
    <!-- Holds the room of an image, so that the rows and the column keep their size. -->
    <span
        style:height={`${column.size ?? SIZE}px`}
        style:width={`${column.imageWidth ?? column.size ?? SIZE}px`}
        class={cn(
            'inline-flex items-center justify-center bg-muted align-middle text-muted-foreground',
            column.circular ? 'rounded-full' : 'rounded-sm',
        )}
    >
        <ImageIcon aria-hidden="true" class="size-4" />
        <span class="sr-only">{t('values.no_image')}</span>
    </span>
{/if}
