import { toValue, watchPostEffect, type MaybeRefOrGetter } from 'vue';

// Centres the current page's item in the sidebar's scrolling part when it is out of view, as the sidebar mounts and on
// each `page`. The observer's first call comes once the phone's sheet has laid the sidebar out.
export function useCurrentItemInView(nav: MaybeRefOrGetter<HTMLElement | null>, page: MaybeRefOrGetter<string>) {
    watchPostEffect((onCleanup) => {
        toValue(page);
        const element = toValue(nav);
        const scroller = element?.closest<HTMLElement>('[data-sidebar="content"]');
        if (!element || !scroller) return;
        const observer = new ResizeObserver(() => {
            const view = scroller.getBoundingClientRect();
            if (view.height === 0) return;
            observer.disconnect();
            const item = element.querySelector('[aria-current="page"]')?.getBoundingClientRect();
            if (!item || (item.top >= view.top && item.bottom <= view.bottom)) return;
            scroller.scrollTop += item.top + item.height / 2 - view.top - view.height / 2;
        });
        observer.observe(scroller);
        onCleanup(() => observer.disconnect());
    });
}
