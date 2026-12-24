<script lang="ts">
    import { expiresSoon, isExpired, refreshDelay, type ShownFile } from '@halogenhq/core/files';
    import { onDestroy, tick, untrack } from 'svelte';
    import { useTranslator } from '@/lib/i18n';
    import { useFileRefresh } from './file-refresh';
    import ZoomedImage from './zoomed-image.svelte';

    // One file, whose URL stays as it is while it shows: a refresh gives another, and a PDF would start over. An expired
    // one is asked for first, and one that fails once more.
    let { file, zoom = $bindable() }: { file: ShownFile; zoom: number } = $props();
    const t = useTranslator();
    const refresh = useFileRefresh();

    let url = $state(untrack(() => (refresh.current && expiresSoon(file) ? null : file.url)));
    let status = $state<'loading' | 'shown' | 'failed'>('loading');
    // A frame says nothing of a PDF that it can't load, so one whose link can't be asked for again isn't tried.
    const unread = untrack(
        () => file.viewer === 'pdf' && (navigator.pdfViewerEnabled === false || (!refresh.current && isExpired(file))),
    );

    let refreshes = $state(0);
    let isAwaited = untrack(() => url === null);
    let isGone = false;
    onDestroy(() => (isGone = true));

    async function ask() {
        await refresh.current?.();
        await tick();
        if (isGone) return;
        if (isAwaited) {
            isAwaited = false;
            // The element says nothing more of a URL that it tried.
            if (url === file.url) status = 'failed';
            url = file.url;
        }
        refreshes += 1;
    }

    const refreshable = $derived(refresh.current !== null);
    $effect(() => {
        const delay = refreshable ? refreshDelay(file.expiresAt, refreshes > 0) : null;
        if (delay === null) return;
        const timer = setTimeout(() => void ask(), delay);
        return () => clearTimeout(timer);
    });

    let isRetried = false;
    function onError() {
        if (!refresh.current || isRetried) return void (status = 'failed');
        isRetried = true;
        isAwaited = true;
        status = 'loading';
        void ask();
    }
    const onReady = () => (status = 'shown');

    const problem = $derived.by(() => {
        if (!unread && status !== 'failed') return null;
        if (isExpired(file)) return t('files.viewer.expired');
        return t(unread ? 'files.viewer.no_pdf' : 'files.viewer.failed');
    });
</script>

<div class="@container-size relative flex min-h-0 flex-1 overflow-hidden rounded-md bg-muted">
    {#if problem}
        <p role="alert" class="m-auto max-w-sm p-4 text-center text-sm text-muted-foreground">{problem}</p>
    {:else}
        {#if status === 'loading'}
            <p role="status" class="absolute inset-0 m-auto h-fit text-center text-sm text-muted-foreground">
                {t('files.viewer.loading')}
            </p>
        {/if}
        {#if url}
            {#if file.viewer === 'image'}
                {#key url}<ZoomedImage bind:zoom name={file.name} {url} {onReady} {onError} />{/key}
            {:else if file.viewer === 'pdf'}
                <!-- Without `sandbox`, in which no browser draws a PDF. The panel answers the URL with PDFs alone. -->
                <iframe src={url} title={file.name} class="relative size-full" onload={onReady}></iframe>
            {:else if file.viewer === 'audio'}
                <audio
                    controls
                    src={url}
                    aria-label={file.name}
                    class="m-auto w-full max-w-xl px-4"
                    onloadedmetadata={onReady}
                    onerror={onError}
                ></audio>
            {:else if file.viewer === 'video'}
                <!-- svelte-ignore a11y_media_has_caption -->
                <video
                    controls
                    playsinline
                    src={url}
                    aria-label={file.name}
                    class="size-full object-contain"
                    onloadedmetadata={onReady}
                    onerror={onError}
                ></video>
            {/if}
        {/if}
    {/if}
</div>
