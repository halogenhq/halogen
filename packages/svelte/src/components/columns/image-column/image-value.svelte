<script module lang="ts">
    import type { ImageColumn } from '@halogenhq/core';
    import { imageAlt, imagesOf, openLabel, type ShownImage } from '@halogenhq/core/files';

    export type ImageFormat = Pick<
        ImageColumn,
        | 'alt'
        | 'decorative'
        | 'circular'
        | 'size'
        | 'defaultUrl'
        | 'stacked'
        | 'limit'
        | 'imageWidth'
        | 'square'
        | 'ring'
        | 'overlap'
        | 'wrap'
    >;

    // In pixels.
    const OVERLAP = 8;
    const RING = 2;

    // An entry's images or colors stay on one line unless the entry wraps them, or its place is a phone's. The entry is the
    // container: one here would have no width beside a button, where the value's own width counts.
    export const NARROW_VALUES =
        'min-w-0 @max-md:[&_[data-cell-values]]:flex-wrap [&_[data-cell-values]_img]:max-w-full';

    export const OPENS_IMAGE =
        'block cursor-zoom-in outline-none focus-visible:relative focus-visible:ring-2 focus-visible:ring-ring';
</script>

<script lang="ts">
    import FileIcon from '@lucide/svelte/icons/file';
    import { Placeholder } from '@/components/columns/placeholder';
    import OpenedFile from '@/components/files/opened-file.svelte';
    import { useFileViewer } from '@/components/files/use-file-viewer.svelte';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';
    import { styleOf } from '@/lib/style';
    import IconBox from './icon-box.svelte';

    let {
        format,
        value,
        size,
        placeholder,
    }: { format: ImageFormat; value: unknown; size: number; placeholder?: string | null } = $props();
    const t = useTranslator();

    const sources = $derived.by((): ShownImage[] => {
        const images = imagesOf(value);
        return images.length || !format.defaultUrl ? images : [{ url: format.defaultUrl }];
    });
    const files = $derived(sources.flatMap(({ file }) => file ?? []));
    const viewer = useFileViewer(() => files);
    const shown = $derived(format.limit ? sources.slice(0, format.limit) : sources);
    const more = $derived(sources.length - shown.length);
    const rounded = $derived(format.circular ? 'rounded-full' : 'rounded-sm');

    const px = (length: number | string) => (typeof length === 'number' ? `${length}px` : length);
    function sizeOf(index: number, hasPicture = true) {
        const height = format.size ?? size;
        const isCropped = format.circular || format.square || format.stacked || !hasPicture;
        return styleOf({
            height: px(height),
            width: px(format.imageWidth ?? (isCropped ? height : 'auto')),
            ...(format.stacked && {
                'margin-inline-start': px(index ? -(format.overlap ?? OVERLAP) : 0),
                'box-shadow': `0 0 0 ${format.ring ?? RING}px var(--color-background)`,
            }),
        });
    }
</script>

{#snippet image(url: string | undefined, index: number, alt: string)}
    <img src={url} {alt} loading="lazy" style={sizeOf(index)} class={cn('max-w-none object-cover', rounded)} />
{/snippet}

{#if sources.length === 0}
    <Placeholder text={placeholder} />
{:else}
    <span
        data-cell-values=""
        class={cn('inline-flex items-center align-middle', format.wrap && 'flex-wrap', !format.stacked && 'gap-1')}
    >
        {#if format.stacked && files.length > 0}
            <!-- The images of a stack cover each other, so the stack is one button that opens at its first. -->
            <button
                type="button"
                aria-label={openLabel(t, imageAlt(format) || files[0].name, 0, files.length)}
                class={cn(OPENS_IMAGE, 'inline-flex items-center', format.wrap && 'flex-wrap', rounded)}
                {...viewer.opener(0)}
            >
                {#each shown as { url }, index (index)}{@render image(url, index, '')}{/each}
            </button>
        {:else}
            {#each shown as { url, name, file }, index (index)}
                {#if !url}
                    <IconBox
                        icon={FileIcon}
                        text={imageAlt(format, name)}
                        circular={format.circular}
                        style={sizeOf(index, false)}
                    />
                {:else if file && !format.stacked}
                    <button
                        type="button"
                        aria-label={openLabel(t, imageAlt(format) || file.name, files.indexOf(file), files.length)}
                        class={cn(OPENS_IMAGE, 'shrink-0', rounded)}
                        {...viewer.opener(files.indexOf(file))}
                    >
                        {@render image(url, index, '')}
                    </button>
                {:else}
                    {@render image(url, index, imageAlt(format, name))}
                {/if}
            {/each}
        {/if}
        {#if more > 0}
            <span class={cn('text-xs text-muted-foreground', format.stacked && 'ps-3')}>
                {t('table.list.more', { count: more })}
            </span>
        {/if}
        <OpenedFile {viewer} />
    </span>
{/if}
