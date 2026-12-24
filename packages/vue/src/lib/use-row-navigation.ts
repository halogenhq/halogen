import { computed, onBeforeUnmount, onMounted, reactive, type ComputedRef } from 'vue';

type Kind = 'rows' | 'cards';

// The tables and the boards on the page that the keyboard moves along, which the shortcut sheet lists the keys of.
const mounted = reactive<Record<Kind, number>>({ rows: 0, cards: 0 });

export function useHasNavigation(kind: Kind): ComputedRef<boolean> {
    return computed(() => mounted[kind] > 0);
}

export function useNavigation(kind: Kind) {
    onMounted(() => mounted[kind]++);
    onBeforeUnmount(() => mounted[kind]--);
}
