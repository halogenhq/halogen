import { onBeforeUnmount, onMounted, readonly, ref, type Ref } from 'vue';

const MOBILE_BREAKPOINT = 768;

// The sidebar primitive's own switch, at its `md`.
export function useIsMobile(): Readonly<Ref<boolean>> {
    const isMobile = ref(false);
    let media: MediaQueryList | undefined;
    const read = () => (isMobile.value = window.innerWidth < MOBILE_BREAKPOINT);
    onMounted(() => {
        media = window.matchMedia(`(max-width: ${MOBILE_BREAKPOINT - 1}px)`);
        media.addEventListener('change', read);
        read();
    });
    onBeforeUnmount(() => media?.removeEventListener('change', read));
    return readonly(isMobile);
}
