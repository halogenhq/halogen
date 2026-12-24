import { router } from '@inertiajs/svelte';
import { onMount, untrack } from 'svelte';

const PAUSE = 500;

// A text that the history's entry keeps, as Inertia's `useRemember` does, but written once the user pauses, and before
// a visit or as its box closes: WebKit refuses more than 100 writes to the history in 10 seconds.
export function useRememberedDraft(key: string): { current: string } {
    let draft = $state((router.restore(key) as string | undefined) ?? '');
    let kept = untrack(() => draft);
    const keep = () => {
        if (kept === draft) return;
        kept = draft;
        router.remember(kept, key);
    };

    $effect(() => {
        void draft;
        const timer = setTimeout(keep, PAUSE);
        return () => clearTimeout(timer);
    });

    onMount(() => {
        const stop = router.on('before', () => keep());
        return () => {
            stop();
            keep();
        };
    });

    return {
        get current() {
            return draft;
        },
        set current(text) {
            draft = text;
        },
    };
}
