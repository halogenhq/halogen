import { watchMonthRoom, WIDE_MONTH } from '@halogenhq/core/calendar';
import { onBeforeUnmount, onMounted, shallowRef, type Ref } from 'vue';

export function useMonthRoom(frame: Readonly<Ref<HTMLElement | null>>) {
    const room = shallowRef(WIDE_MONTH);
    let stop: (() => void) | undefined;
    onMounted(() => {
        if (frame.value) stop = watchMonthRoom(frame.value, (next) => (room.value = next));
    });
    onBeforeUnmount(() => stop?.());
    return room;
}
