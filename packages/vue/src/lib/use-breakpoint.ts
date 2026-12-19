import { trim, type ScreenSize } from '@halogenhq/core';
import { onBeforeUnmount, onMounted, readonly, ref, toValue, watch, type MaybeRefOrGetter, type Ref } from 'vue';

// The theme's breakpoints stay as its CSS sets them, so each is read once, into one media query list.
const below = new Map<ScreenSize, MediaQueryList>();

// Before the theme's CSS has loaded, a breakpoint has no width yet, and nothing is kept.
function mediaBelow(breakpoint: ScreenSize): MediaQueryList | undefined {
    const known = below.get(breakpoint);
    if (known) return known;
    const width = trim(getComputedStyle(document.documentElement).getPropertyValue(`--breakpoint-${breakpoint}`));
    if (!width) return undefined;
    const media = window.matchMedia(`(width < ${width})`);
    below.set(breakpoint, media);
    return media;
}

// As Tailwind's `max-*` variants match, once the component has mounted. The server's markup is a wide window's, so a
// page that it rendered matches once it has hydrated. Only a component that must switch with the window reads it, such
// as a popover that becomes a bottom sheet on a phone; content follows its container instead.
export function useIsBelow(breakpoint: MaybeRefOrGetter<ScreenSize>): Readonly<Ref<boolean>> {
    const matches = ref(false);
    let media: MediaQueryList | undefined;
    const read = () => (matches.value = media?.matches ?? false);
    const follow = (size: ScreenSize) => {
        media?.removeEventListener('change', read);
        media = mediaBelow(size);
        media?.addEventListener('change', read);
        read();
    };
    onMounted(() => {
        follow(toValue(breakpoint));
        watch(() => toValue(breakpoint), follow);
    });
    onBeforeUnmount(() => media?.removeEventListener('change', read));
    return readonly(matches);
}
