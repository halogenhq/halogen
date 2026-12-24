import { onBeforeUnmount, onMounted } from 'vue';

// Runs `start` once as the component mounts, and what it returns as the component leaves. An effect would run it again
// with whatever it read of the page.
export function useWhileMounted(start: () => () => void) {
    let stop: (() => void) | undefined;
    onMounted(() => (stop = start()));
    onBeforeUnmount(() => stop?.());
}
