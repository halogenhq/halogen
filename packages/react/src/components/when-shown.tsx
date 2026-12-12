import { isWriting } from '@halogenhq/core';
import { router, usePage } from '@inertiajs/react';
import { useEffect, useRef, useState, type ReactNode } from 'react';
import { useIsWriting } from '@/lib/writes';

type WhenShownProps = { prop: string; eager?: boolean; wait?: boolean; fallback: ReactNode; children: ReactNode };

/**
 * `children` once the page has `prop`, or once its load failed and the page rescued it, and `fallback` until then,
 * which asks for `prop` alone when it scrolls into view, or at once when `eager`. Inertia's `<WhenVisible>` does the
 * same, but asks even while a save is in flight, whose flashed toast the two requests then race for (see
 * `isWriting`), and asks again for a prop that the page rescued for as long as it shows; this waits for the save to
 * finish, and asks once.
 */
export function WhenShown({ prop, eager = false, wait = false, fallback, children }: WhenShownProps) {
    const page = usePage();
    // The server leaves `rescuedProps` out when it rescued none.
    const loaded = page.props[prop] !== undefined || new Set(page.rescuedProps).has(prop);
    const writing = useIsWriting();
    const ref = useRef<HTMLDivElement>(null);
    const [shown, setShown] = useState(false);
    const fetching = useRef(false);

    useEffect(() => {
        if (loaded || eager || !ref.current) return;
        const observer = new IntersectionObserver(([entry]) => setShown(entry.isIntersecting));
        observer.observe(ref.current);
        return () => observer.disconnect();
    }, [loaded, eager]);

    useEffect(() => {
        if (loaded || wait || !(shown || eager) || writing || isWriting() || fetching.current) return;
        fetching.current = true;
        router.reload({ only: [prop], preserveErrors: true, onFinish: () => (fetching.current = false) });
    }, [loaded, wait, shown, eager, writing, prop]);

    return loaded ? children : <div ref={ref}>{fallback}</div>;
}
