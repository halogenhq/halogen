import { onMounted } from 'vue';

// Focuses the control with this id. A browser heeds `autofocus` only while it loads a document, not on a later visit.
export function useFocusOnMount(id: () => string | false | undefined) {
    onMounted(() => {
        const name = id();
        if (name) document.getElementById(name)?.focus({ preventScroll: true });
    });
}
