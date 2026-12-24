import { router } from '@inertiajs/vue3';
import { onBeforeUnmount, onMounted, ref, watch, type Ref } from 'vue';

const PAUSE = 500;

// A text that the history's entry keeps, as Inertia's `useRemember` does, but written once the user pauses, and before
// a visit or as its box closes: WebKit refuses more than 100 writes to the history in 10 seconds.
export function useRememberedDraft(key: string): Ref<string> {
    const draft = ref((router.restore(key) as string | undefined) ?? '');
    let kept = draft.value;
    const keep = () => {
        if (kept === draft.value) return;
        kept = draft.value;
        router.remember(kept, key);
    };

    watch(draft, (_, __, onCleanup) => {
        const timer = setTimeout(keep, PAUSE);
        onCleanup(() => clearTimeout(timer));
    });

    let stop: (() => void) | undefined;
    onMounted(() => (stop = router.on('before', () => keep())));
    onBeforeUnmount(() => {
        stop?.();
        keep();
    });

    return draft;
}
