import { watchMonthRoom, WIDE_MONTH } from '@halogenhq/core/calendar';
import { onMount } from 'svelte';
import type { Current } from '@/lib/use-snapshot.svelte';

export function useMonthRoom(frame: () => HTMLElement | null): Current<typeof WIDE_MONTH> {
    let room = $state.raw(WIDE_MONTH);
    onMount(() => {
        const element = frame();
        return element ? watchMonthRoom(element, (next) => (room = next)) : undefined;
    });
    return {
        get current() {
            return room;
        },
    };
}
