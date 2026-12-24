import { router } from '@inertiajs/react';
import { useEffect, useEffectEvent, useRef, useState } from 'react';

const PAUSE = 500;

// A text that the history's entry keeps, as Inertia's `useRemember` does, but written once the user pauses, and before
// a visit or as its box closes: WebKit refuses more than 100 writes to the history in 10 seconds.
export function useRememberedDraft(key: string) {
    const [draft, setDraft] = useState(() => (router.restore(key) as string | undefined) ?? '');
    const kept = useRef(draft);
    const keep = useEffectEvent(() => {
        if (kept.current === draft) return;
        kept.current = draft;
        router.remember(draft, key);
    });

    useEffect(() => {
        const timer = setTimeout(() => keep(), PAUSE);
        return () => clearTimeout(timer);
    }, [draft]);

    useEffect(() => {
        const stop = router.on('before', () => keep());
        return () => {
            stop();
            keep();
        };
    }, []);

    return [draft, setDraft] as const;
}
