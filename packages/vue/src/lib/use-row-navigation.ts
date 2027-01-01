import {
    computed,
    onBeforeUnmount,
    onMounted,
    reactive,
    toValue,
    watch,
    type ComputedRef,
    type MaybeRefOrGetter,
} from 'vue';

type Kind = 'rows' | 'branches' | 'cells' | 'cards';

// The tables that the keyboard moves along, those of them with branches, the cells that the user types in, and the
// boards, which the shortcut sheet lists the keys of.
const mounted = reactive<Record<Kind, number>>({ rows: 0, branches: 0, cells: 0, cards: 0 });

export function useHasNavigation(kind: Kind): ComputedRef<boolean> {
    return computed(() => mounted[kind] > 0);
}

export function useNavigation(kind: Kind, isShown: MaybeRefOrGetter<boolean> = true) {
    let counted = false;
    const count = (shown: boolean) => {
        if (shown === counted) return;
        counted = shown;
        mounted[kind] += shown ? 1 : -1;
    };
    onMounted(() => watch(() => toValue(isShown), count, { immediate: true }));
    onBeforeUnmount(() => count(false));
}
