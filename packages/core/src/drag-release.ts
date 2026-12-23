type Moves<State> = { get(): State; subscribe(listener: () => void): () => void };

// A link that prefetches on the press follows the release itself, before the click that UI SDK stops, so the release that
// ends a drag, a cancelled one too, stops here. `press` is a mouse's: a finger's drag releases no mouse.
export function stopDragRelease<State>(
    press: PointerEvent,
    moves: Moves<State>,
    isDragging: (state: State) => boolean,
) {
    if (press.pointerType !== 'mouse') return;
    const { ownerDocument } = press.target as Element;
    const ended = new AbortController();
    const once = { capture: true, signal: ended.signal };
    let dragged = false;
    const unsubscribe = moves.subscribe(() => {
        dragged ||= isDragging(moves.get());
    });
    ended.signal.addEventListener('abort', unsubscribe);
    ownerDocument.addEventListener(
        'mouseup',
        (event) => {
            if (dragged) event.stopPropagation();
            ended.abort();
        },
        once,
    );
    ownerDocument.addEventListener('pointerdown', () => ended.abort(), once);
}
