import { trim, type ScreenSize } from '@halogenhq/core';
import { onMounted, readonly, toValue, watch, type MaybeRefOrGetter, type Ref } from 'vue';
import { useBrowserState } from '@/lib/use-hydrated';

export type Breakpoint = ScreenSize | '2xl';

// The theme's breakpoints stay as its CSS sets them, so each is read once, into one media query list.
const below = new Map<Breakpoint, MediaQueryList>();

// Before the theme's CSS has loaded, a breakpoint has no width yet, and nothing is kept.
function mediaBelow(breakpoint: Breakpoint): MediaQueryList | undefined {
    const known = below.get(breakpoint);
    if (known) return known;
    const width = trim(getComputedStyle(document.documentElement).getPropertyValue(`--breakpoint-${breakpoint}`));
    if (!width) return undefined;
    const media = window.matchMedia(`(width < ${width})`);
    below.set(breakpoint, media);
    return media;
}

// What `useIsBelow` reads, once, outside a component. Undefined while the breakpoint has no width.
export function isBelow(breakpoint: Breakpoint): boolean | undefined {
    return mediaBelow(breakpoint)?.matches;
}

// As Tailwind's `max-*` variants match, from the first render on. The server's markup is a wide window's, so a page
// that it rendered matches once it has hydrated. Only a component that must switch with the window reads it, such
// as a popover that becomes a bottom sheet on a phone; content follows its container instead.
export function useIsBelow(breakpoint: MaybeRefOrGetter<Breakpoint>): Readonly<Ref<boolean>> {
    const matches = useBrowserState(
        () => false,
        () => isBelow(toValue(breakpoint)) ?? false,
    );
    onMounted(() =>
        watch(
            () => toValue(breakpoint),
            (size, _, onCleanup) => {
                let media = mediaBelow(size);
                const read = () => (matches.value = media?.matches ?? false);
                // WebKit runs the bundle without waiting for the stylesheets of the document's head, so the component
                // can mount before the theme's: its breakpoint is read again as each stylesheet loads, until one sets it.
                const loaded = (event: Event) => {
                    if (!(event.target instanceof HTMLLinkElement)) return;
                    media = mediaBelow(size);
                    if (!media) return;
                    document.removeEventListener('load', loaded, true);
                    media.addEventListener('change', read);
                    read();
                };
                if (media) media.addEventListener('change', read);
                else document.addEventListener('load', loaded, true);
                read();
                onCleanup(() => {
                    document.removeEventListener('load', loaded, true);
                    media?.removeEventListener('change', read);
                });
            },
            { immediate: true },
        ),
    );
    return readonly(matches);
}
