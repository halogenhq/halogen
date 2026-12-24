import { watchPageVisits } from '@halogenhq/core';
import { onBeforeUnmount, onMounted, readonly, ref, type Ref } from 'vue';

// The address of the page that a visit is on its way to.
export function usePendingPage(): Readonly<Ref<string | undefined>> {
    const url = ref<string>();
    let stop: (() => void) | undefined;
    onMounted(() => (stop = watchPageVisits((address) => (url.value = address))));
    onBeforeUnmount(() => stop?.());
    return readonly(url);
}
