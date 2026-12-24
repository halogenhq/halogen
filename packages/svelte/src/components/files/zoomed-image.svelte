<script lang="ts">
    import { untrack } from 'svelte';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';
    import { styleOf } from '@/lib/style';

    // It fits the window at a zoom of 1, and past it scrolls about its middle, which the arrows, a finger and a wheel
    // do.
    let {
        name,
        url,
        zoom = $bindable(),
        onReady,
        onError,
    }: { name: string; url: string; zoom: number; onReady: () => void; onError: () => void } = $props();
    const t = useTranslator();
    let scroller: HTMLElement;
    let size = $state.raw<{ width: number; height: number }>();

    let last = untrack(() => zoom);
    $effect(() => {
        const ratio = zoom / last;
        last = zoom;
        if (ratio === 1) return;
        scroller.scrollLeft = (scroller.scrollLeft + scroller.clientWidth / 2) * ratio - scroller.clientWidth / 2;
        scroller.scrollTop = (scroller.scrollTop + scroller.clientHeight / 2) * ratio - scroller.clientHeight / 2;
    });

    const style = $derived.by(() => {
        if (!size) return undefined;
        const scale = size.width / size.height;
        return styleOf({
            width: `calc(${zoom} * min(${size.width}px, 100cqw, 100cqh * ${scale}))`,
            'aspect-ratio': String(scale),
        });
    });

    function onload(event: Event) {
        const { naturalWidth, naturalHeight } = event.currentTarget as HTMLImageElement;
        if (naturalWidth && naturalHeight) size = { width: naturalWidth, height: naturalHeight };
        onReady();
    }
</script>

<!-- Left to right, as an image is, so that its scroll counts from the left. The buttons zoom for whoever can't click
twice, and the focus is what lets the arrows scroll. -->
<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
<div
    bind:this={scroller}
    dir="ltr"
    role="group"
    aria-label={t('files.viewer.image', { zoom: zoom * 100 })}
    tabindex={zoom > 1 ? 0 : -1}
    class="flex size-full overflow-auto rounded-md outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-inset"
    ondblclick={() => (zoom = zoom === 1 ? 2 : 1)}
>
    <img
        src={url}
        alt={name}
        class={cn('m-auto max-w-none shrink-0', !size && 'opacity-0')}
        {style}
        {onload}
        onerror={onError}
    />
</div>
