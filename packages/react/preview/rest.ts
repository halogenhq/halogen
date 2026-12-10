import { whenLoaded } from '@/components/suspense';

/** Resolves once the browser has drawn a frame: the second animation frame's callbacks run after the first's paint. */
async function drawn(): Promise<void> {
    for (let frame = 0; frame < 2; frame += 1) await new Promise((painted) => requestAnimationFrame(painted));
}

/**
 * Resolves once `document` is at rest: a frame has been drawn in which nothing that the scene draws is loading (no
 * boundary shows its fallback, no icon its placeholder, no toast waits to be added), no font is loading (the frame's
 * layout has asked for every font its text uses), and no animation that ends is running (`Document.getAnimations()`
 * holds CSS animations and transitions too, such as a toast's entry). What one of those waits for can start another, as
 * a field's chunk draws an icon, so the frame after it is checked again. An endless animation, such as a spinner's,
 * never ends, and a document that shows one is at rest around it.
 */
export async function atRest(
    document: Document = window.document,
    loaded: () => Promise<void> | undefined = whenLoaded,
): Promise<void> {
    for (;;) {
        await drawn();
        const waits: Promise<unknown>[] = document
            .getAnimations()
            .filter(
                ({ playState, effect }) => playState === 'running' && effect?.getComputedTiming().endTime !== Infinity,
            )
            .map(({ finished }) => finished);
        if (document.fonts.status === 'loading') waits.push(document.fonts.ready);
        const loading = loaded();
        if (loading) waits.push(loading);
        if (waits.length === 0) return;
        // A cancelled animation rejects `finished`, and has stopped as well.
        await Promise.allSettled(waits);
    }
}
