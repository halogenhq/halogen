import { useLayoutEffect, useRef } from 'react';

// Centres the current page's item in the sidebar's scrolling part when it is out of view, as the sidebar mounts and on
// each `page`. The observer's first call comes once the phone's sheet has laid the sidebar out.
export function useCurrentItemInView(page: string) {
    const nav = useRef<HTMLElement>(null);
    useLayoutEffect(() => {
        const scroller = nav.current?.closest<HTMLElement>('[data-sidebar="content"]');
        if (!scroller) return;
        const observer = new ResizeObserver(() => {
            const view = scroller.getBoundingClientRect();
            if (view.height === 0) return;
            observer.disconnect();
            const item = nav.current?.querySelector('[aria-current="page"]')?.getBoundingClientRect();
            if (!item || (item.top >= view.top && item.bottom <= view.bottom)) return;
            scroller.scrollTop += item.top + item.height / 2 - view.top - view.height / 2;
        });
        observer.observe(scroller);
        return () => observer.disconnect();
    }, [page]);
    return nav;
}
