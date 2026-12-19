import { computed, onBeforeUnmount, onMounted, ref, type ComputedRef } from 'vue';

// The tables on the page whose rows the keyboard moves along, which the shortcut sheet lists the keys of.
const mounted = ref(0);

export function useHasRowNavigation(): ComputedRef<boolean> {
    return computed(() => mounted.value > 0);
}

export function useRowNavigation() {
    onMounted(() => mounted.value++);
    onBeforeUnmount(() => mounted.value--);
}
