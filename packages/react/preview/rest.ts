import { whenLoaded } from '@/components/suspense';

// The second animation frame's callbacks run after the first's paint.
async function drawn(): Promise<void> {
    for (let frame = 0; frame < 2; frame += 1) await new Promise((painted) => requestAnimationFrame(painted));
}

// At rest, a drawn frame shows no loading boundary, icon or toast, no font is loading and no animation that ends is
// running (`Document.getAnimations()` holds CSS animations and transitions too). What one of those waits for can start
// another, as a field's chunk draws an icon, so the frame after it is checked again. An endless animation, such as a
// spinner's, doesn't count, nor does one that follows the scroll, which runs for as long as its element is drawn.
export async function atRest(
    document: Document = window.document,
    loaded: () => Promise<void> | undefined = whenLoaded,
): Promise<void> {
    for (;;) {
        await drawn();
        const waits: Promise<unknown>[] = document
            .getAnimations()
            .filter(
                ({ playState, timeline, effect }) =>
                    playState === 'running' &&
                    timeline === document.timeline &&
                    effect?.getComputedTiming().endTime !== Infinity,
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
