import { onBeforeUnmount, onMounted, shallowRef, type Ref } from 'vue';

// In root ems: seven days share it, and a day of less than 5 has no room for a time and a title.
const MONTH_WIDTH = 40;

// Whether the calendar has no room for a month's events, and whether it opened so: it keeps its view as its room changes
// under the user.
export function useMonthRoom(frame: Readonly<Ref<HTMLElement | null>>) {
    const room = shallowRef({ opensNarrow: false, isNarrow: false });
    let observer: ResizeObserver | undefined;
    onMounted(() => {
        const element = frame.value;
        if (!element) return;
        const rem = Number.parseFloat(getComputedStyle(document.documentElement).fontSize) || 16;
        const measure = () => element.clientWidth > 0 && element.clientWidth < MONTH_WIDTH * rem;
        const opensNarrow = measure();
        room.value = { opensNarrow, isNarrow: opensNarrow };
        observer = new ResizeObserver(() => {
            const isNarrow = measure();
            if (room.value.isNarrow !== isNarrow) room.value = { opensNarrow, isNarrow };
        });
        observer.observe(element);
    });
    onBeforeUnmount(() => observer?.disconnect());
    return room;
}
