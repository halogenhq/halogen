import { getCurrentInstance, onMounted, readonly, ref, type Ref } from 'vue';

// Whether the component takes over markup of the server's, whose vnode has its node before its setup runs. A lazy part
// does so long after the page around it has mounted.
export const isHydrating = () => typeof window !== 'undefined' && !!getCurrentInstance()?.vnode.el;

// `false` while the server renders the page and while the browser takes its markup over, whose first render has to draw
// the same, and `true` once the component has mounted. A component that the browser draws itself starts from `true`.
export function useIsHydrated(): Readonly<Ref<boolean>> {
    const isHydrated = ref(typeof window !== 'undefined' && !isHydrating());
    onMounted(() => (isHydrated.value = true));
    return readonly(isHydrated);
}

// The state that the browser keeps, as `ref(read())`. A page that the server rendered starts from `rendered`, which the
// server knows, and takes the browser's once it has hydrated.
export function useBrowserState<T>(rendered: () => T, read: () => T): Ref<T> {
    if (typeof window === 'undefined') return ref(rendered()) as Ref<T>;
    if (!isHydrating()) return ref(read()) as Ref<T>;
    const state = ref(rendered()) as Ref<T>;
    onMounted(() => (state.value = read()));
    return state;
}
