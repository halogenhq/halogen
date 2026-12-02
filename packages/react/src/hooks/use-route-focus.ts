import { router } from '@inertiajs/react';
import { useEffect, useLayoutEffect, useRef, type RefObject } from 'react';
import { announce } from '@/components/live-region';

/**
 * After a visit to another page, or back or forward through the history, moves the focus to `heading`, the page's
 * `h1`, and announces `title`, the page's title, as a full page load would. The focus would otherwise stay on the
 * link that was followed, or fall to the body when that link is gone. A visit that stays on its URL, such as a sort,
 * a save that fails validation or a delete from the list, leaves the focus where it is.
 */
export function useRouteFocus(heading: RefObject<HTMLElement | null>, title: string) {
    const current = useRef(title);

    // Inertia renders the new page before it fires `navigate`, so the title is the new page's by then.
    useLayoutEffect(() => {
        current.current = title;
    }, [title]);

    useEffect(
        () =>
            router.on('navigate', (event) => {
                if (event.detail.type === 'initial') return;
                heading.current?.focus({ preventScroll: true });
                announce(current.current);
            }),
        [heading],
    );
}
