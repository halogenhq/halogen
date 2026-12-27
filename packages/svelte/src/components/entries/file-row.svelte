<script module lang="ts">
    import type { FileViewer } from '@halogenhq/core';
    import type { LucideIcon } from '@lucide/svelte';
    import FileIcon from '@lucide/svelte/icons/file';
    import FileTextIcon from '@lucide/svelte/icons/file-text';
    import FilmIcon from '@lucide/svelte/icons/film';
    import ImageIcon from '@lucide/svelte/icons/image';
    import MusicIcon from '@lucide/svelte/icons/music';

    const ICONS: Record<FileViewer, LucideIcon> = {
        image: ImageIcon,
        pdf: FileTextIcon,
        audio: MusicIcon,
        video: FilmIcon,
    };
</script>

<script lang="ts">
    import type { FileDetails } from '@halogenhq/core';
    import { fileKind, formatBytes } from '@halogenhq/core/files';
    import DownloadIcon from '@lucide/svelte/icons/download';
    import DownloadLink from '@/components/files/download-link.svelte';
    import type { FileOpeners } from '@/components/files/use-file-viewer.svelte';
    import { Button } from '@/components/patterns/button';
    import { Item, ItemActions, ItemContent, ItemDescription, ItemMedia, ItemTitle } from '@/components/ui/item';
    import { useFormattingLocale } from '@/lib/format';
    import { useTranslator } from '@/lib/i18n';

    // `open` is the viewer's opener of a file that the browser shows.
    let { file, open }: { file: FileDetails; open?: ReturnType<FileOpeners['opener']> } = $props();
    const t = useTranslator();
    const locale = useFormattingLocale();
    const facts = $derived(
        file.downloadUrl
            ? [fileKind(file) ?? t('files.kind'), file.size !== undefined && formatBytes(file.size, locale.current)]
            : [t('files.missing')],
    );
    const KindIcon = $derived(file.viewer ? ICONS[file.viewer] : FileIcon);
</script>

<Item variant="outline" size="sm">
    {#snippet render({ props, children })}<li {...props}>{@render children?.()}</li>{/snippet}
    <ItemMedia variant="icon"><KindIcon aria-hidden="true" /></ItemMedia>
    <ItemContent class="min-w-0">
        <ItemTitle class="max-w-full overflow-visible">
            {#if open}
                <Button
                    type="button"
                    variant="link"
                    aria-label={t('files.open', { name: file.name })}
                    class="-mx-px h-auto min-w-0 shrink p-0 pointer-coarse:-my-3"
                    {...open}
                >
                    <span class="truncate">{file.name}</span>
                </Button>
            {:else}
                <span class="truncate">{file.name}</span>
            {/if}
        </ItemTitle>
        <ItemDescription>{facts.filter(Boolean).join(' · ')}</ItemDescription>
    </ItemContent>
    {#if file.downloadUrl}
        <ItemActions>
            <Button variant="ghost" size="icon-sm" aria-label={t('files.download', { name: file.name })}>
                {#snippet render({ props })}
                    <DownloadLink {file} {...props}><DownloadIcon aria-hidden="true" /></DownloadLink>
                {/snippet}
            </Button>
        </ItemActions>
    {/if}
</Item>
