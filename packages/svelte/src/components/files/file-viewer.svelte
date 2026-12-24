<script lang="ts">
    import { fileKind, formatBytes, zoomBy, ZOOMS, type ShownFile } from '@halogenhq/core/files';
    import ChevronLeftIcon from '@lucide/svelte/icons/chevron-left';
    import ChevronRightIcon from '@lucide/svelte/icons/chevron-right';
    import DownloadIcon from '@lucide/svelte/icons/download';
    import ExternalLinkIcon from '@lucide/svelte/icons/external-link';
    import ScanIcon from '@lucide/svelte/icons/scan';
    import ZoomInIcon from '@lucide/svelte/icons/zoom-in';
    import ZoomOutIcon from '@lucide/svelte/icons/zoom-out';
    import { announce } from '@ui-sdk/core';
    import { Button } from '@/components/patterns/button';
    import DialogContent from '@/components/patterns/dialog.svelte';
    import { Dialog, DialogDescription, DialogHeader, DialogTitle } from '@/components/ui/dialog';
    import { body } from '@/lib/body';
    import { cn } from '@/lib/cn';
    import { useFormattingLocale } from '@/lib/format';
    import { useTranslator } from '@/lib/i18n';
    import DownloadLink from './download-link.svelte';
    import FileStage from './file-stage.svelte';
    import ViewerButton from './viewer-button.svelte';

    let {
        files,
        index = $bindable(),
        open,
        onClose,
        onClosed,
    }: {
        files: ShownFile[];
        index: number;
        open: boolean;
        onClose: () => void;
        // After the dialog's exit.
        onClosed: () => void;
    } = $props();
    const t = useTranslator();
    const locale = useFormattingLocale();
    let zoom = $state(1);
    const file = $derived(files[index]);
    const place = $derived({ current: index + 1, total: files.length });
    const several = $derived(files.length > 1);
    const isImage = $derived(file.viewer === 'image');

    function walk(step: number) {
        const next = (index + step + files.length) % files.length;
        zoom = 1;
        announce(t('files.viewer.shown', { ...place, name: files[next].name, current: next + 1 }));
        index = next;
    }

    function onkeydown(event: KeyboardEvent) {
        if (event.defaultPrevented || event.altKey || event.ctrlKey || event.metaKey) return;
        // A player seeks with the arrows, and a zoomed image scrolls with them.
        const held = event.target instanceof HTMLMediaElement || zoom > 1;
        const isRightToLeft = getComputedStyle(event.currentTarget as HTMLElement).direction === 'rtl';
        const isForward = event.key === (isRightToLeft ? 'ArrowLeft' : 'ArrowRight');
        if (several && !held && (event.key === 'ArrowLeft' || event.key === 'ArrowRight')) walk(isForward ? 1 : -1);
        else if (isImage && (event.key === '+' || event.key === '=')) zoom = zoomBy(zoom, 1);
        else if (isImage && event.key === '-') zoom = zoomBy(zoom, -1);
        else if (isImage && event.key === '0') zoom = 1;
        else return;
        event.preventDefault();
    }

    const facts = $derived(
        [
            fileKind(file) ?? t('files.kind'),
            file.size !== undefined && formatBytes(file.size, locale.current),
            several && t('files.viewer.position', place),
        ]
            .filter(Boolean)
            .join(' · '),
    );
</script>

<Dialog
    {open}
    container={body}
    onOpenChange={(next) => next || onClose()}
    onOpenChangeComplete={(next) => next || onClosed()}
>
    <!-- In the body, out of the cell or the entry that opened it, whose styles cap an image. -->
    <DialogContent
        initialFocus="content"
        class={cn('responsive-dialog gap-3 sm:max-w-5xl', (several || file.viewer !== 'audio') && 'h-dvh')}
        {onkeydown}
    >
        <DialogHeader class="gap-1 pe-8">
            <DialogTitle class="leading-snug wrap-anywhere">{file.name}</DialogTitle>
            <DialogDescription>{facts}</DialogDescription>
        </DialogHeader>
        {#key index}<FileStage {file} bind:zoom />{/key}
        <div class="@container flex flex-wrap items-center gap-2">
            {#if several}
                <div class="flex gap-1">
                    <ViewerButton
                        icon={ChevronLeftIcon}
                        label={t('files.viewer.previous')}
                        flips
                        onPress={() => walk(-1)}
                    />
                    <ViewerButton
                        icon={ChevronRightIcon}
                        label={t('files.viewer.next')}
                        flips
                        onPress={() => walk(1)}
                    />
                </div>
            {/if}
            {#if isImage}
                <div class="flex gap-1">
                    <ViewerButton
                        icon={ZoomOutIcon}
                        label={t('files.viewer.zoom_out')}
                        disabled={zoom === 1}
                        onPress={() => (zoom = zoomBy(zoom, -1))}
                    />
                    <ViewerButton
                        icon={ScanIcon}
                        label={t('files.viewer.zoom_reset')}
                        disabled={zoom === 1}
                        onPress={() => (zoom = 1)}
                    />
                    <ViewerButton
                        icon={ZoomInIcon}
                        label={t('files.viewer.zoom_in')}
                        disabled={zoom === ZOOMS.at(-1)}
                        onPress={() => (zoom = zoomBy(zoom, 1))}
                    />
                </div>
            {/if}
            <div class="ms-auto flex gap-1">
                {#if file.downloadUrl}
                    <Button variant="outline" size="sm">
                        {#snippet render({ props, children, state })}
                            <DownloadLink {file} {...props}>{@render children?.(state)}</DownloadLink>
                        {/snippet}
                        <DownloadIcon aria-hidden="true" />
                        <span class="@max-md:sr-only">{t('files.viewer.download')}</span>
                    </Button>
                {/if}
                <Button variant="outline" size="sm">
                    {#snippet render({ props, children, state })}
                        <a {...props} href={file.url} target="_blank" rel="noopener noreferrer">
                            {@render children?.(state)}
                        </a>
                    {/snippet}
                    <ExternalLinkIcon aria-hidden="true" />
                    <span class="@max-md:sr-only">{t('files.viewer.open_tab')}</span>
                </Button>
            </div>
        </div>
    </DialogContent>
</Dialog>
