import { onMount } from 'svelte';

// In root ems: seven days share it, and a day of less than 5 has no room for a time and a title.
const MONTH_WIDTH = 40;

// Whether the calendar has no room for a month's events, and whether it opened so: it keeps its view as its room changes
// under the user.
export function useMonthRoom(frame: () => HTMLElement | null) {
    let opensNarrow = $state(false);
    let isNarrow = $state(false);
    onMount(() => {
        const element = frame();
        if (!element) return;
        const rem = Number.parseFloat(getComputedStyle(document.documentElement).fontSize) || 16;
        const measure = () => element.clientWidth > 0 && element.clientWidth < MONTH_WIDTH * rem;
        opensNarrow = isNarrow = measure();
        const observer = new ResizeObserver(() => (isNarrow = measure()));
        observer.observe(element);
        return () => observer.disconnect();
    });
    return {
        get opensNarrow() {
            return opensNarrow;
        },
        get isNarrow() {
            return isNarrow;
        },
    };
}
