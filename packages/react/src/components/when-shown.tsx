import { isWriting, yieldToWrites } from '@halogenhq/core';
import { router, usePage } from '@inertiajs/react';
import { useEffect, useRef, useState, type ReactNode } from 'react';
import { useIsWriting } from '@/lib/writes';

type WhenShownProps = { prop: string; eager?: boolean; wait?: boolean; fallback: ReactNode; children: ReactNode };

// Shows `children` once the page has `prop`, or once its load failed and the page rescued it. Inertia's `<WhenVisible>`
// asks even during a write, whose page replaces what it loads, and asks again for a prop that the page rescued for as
// long as it shows; this asks once, after the write.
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
        // A busy page can report several changes at once, oldest first, as its layout moves before the observer runs.
        const observer = new IntersectionObserver((entries) => setShown(entries.at(-1)!.isIntersecting));
        observer.observe(ref.current);
        return () => observer.disconnect();
    }, [loaded, eager]);

    useEffect(() => {
        if (loaded || wait || !(shown || eager) || writing || isWriting() || fetching.current) return;
        fetching.current = true;
        router.reload(
            yieldToWrites({ only: [prop], preserveErrors: true, onFinish: () => (fetching.current = false) }),
        );
    }, [loaded, wait, shown, eager, writing, prop]);

    return loaded ? children : <div ref={ref}>{fallback}</div>;
}
