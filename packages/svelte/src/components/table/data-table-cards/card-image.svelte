<script lang="ts">
    import { imageAlt, imagesOf, openLabel } from '@halogenhq/core/files';
    import type { ImageColumn } from '@halogenhq/core/table';
    import { OPENS_IMAGE } from '@/components/columns/image-column';
    import OpenedFile from '@/components/files/opened-file.svelte';
    import { useFileViewer } from '@/components/files/use-file-viewer.svelte';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';

    // The card's image keeps its box whether its record has one, it loads or it fails, so that the lines of every card start
    // at one place, with no broken image's glyph.
    let { column, value }: { column: ImageColumn; value: unknown } = $props();
    const t = useTranslator();
    let failed = $state<string | null>(null);
    const images = $derived(imagesOf(value));
    const image = $derived(images.find((shown) => shown.url));
    const file = $derived(image?.file);
    const url = $derived(image?.url ?? column.defaultUrl ?? null);
    const files = $derived(images.flatMap((shown) => shown.file ?? []));
    const viewer = useFileViewer(() => files);
    const alt = $derived(imageAlt(column, image?.name));
    const box = $derived.by(() => {
        const height = column.size ?? 40;
        return `width: ${column.imageWidth ?? height}px; height: ${height}px`;
    });
</script>

<span
    class={cn('flex shrink-0 overflow-hidden bg-muted', column.circular ? 'rounded-full' : 'rounded-md')}
    data-column={column.name}
    style={box}
>
    {#if url && url !== failed && file}
        <button
            class={cn(OPENS_IMAGE, 'size-full focus-visible:ring-inset')}
            type="button"
            aria-label={openLabel(t, alt || file.name, 0, files.length)}
            {...viewer.opener(0)}
        >
            <img class="size-full object-cover" src={url} alt="" loading="lazy" onerror={() => (failed = url)} />
        </button>
    {:else if url && url !== failed}
        <img class="size-full object-cover" src={url} {alt} loading="lazy" onerror={() => (failed = url)} />
    {/if}
    <OpenedFile {viewer} />
</span>
