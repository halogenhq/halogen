import { toValue, watchPostEffect, type MaybeRefOrGetter } from 'vue';

// Whether a toolbar's chips fit between its controls and the ones at its end, which its `data-inline-chips` says: they
// stand there, or on a line under it. `place` holds one element, as wide as the chips. Measured before the paint, and
// then as any part changes its width.
export function useInlineChips(
    toolbar: MaybeRefOrGetter<HTMLElement | null>,
    place: MaybeRefOrGetter<HTMLElement | null>,
    hasChips: MaybeRefOrGetter<boolean>,
) {
    watchPostEffect((onCleanup) => {
        const row = toValue(toolbar);
        const room = toValue(place);
        const chips = room?.firstElementChild;
        if (!toValue(hasChips) || !row || !room || !chips) return;
        const measure = () => {
            row.setAttribute('data-inline-chips', '');
            const { width } = chips.getBoundingClientRect();
            // Chips that the filters beside the search already say are hidden.
            if (width === 0 || width > room.getBoundingClientRect().width + 0.5) {
                row.removeAttribute('data-inline-chips');
            }
        };
        // In the next frame, as a measure changes the sizes that the observer reads.
        let frame = 0;
        const observer = new ResizeObserver(() => {
            frame ||= requestAnimationFrame(() => {
                frame = 0;
                measure();
            });
        });
        for (const part of [row, ...row.children, chips]) observer.observe(part);
        measure();
        onCleanup(() => {
            cancelAnimationFrame(frame);
            observer.disconnect();
            row.removeAttribute('data-inline-chips');
        });
    });
}
