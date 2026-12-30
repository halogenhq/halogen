const reported = new WeakSet<object>();

// Hands an error that the page went on after to the window's `error` event and the console, as the browser does with
// one that nothing catches, so that a host's error tracker gets it. An error that passes several boundaries counts once.
/** @internal */
export function reportFailure(error: unknown): void {
    if (typeof error === 'object' && error !== null) {
        if (reported.has(error)) return;
        reported.add(error);
    }
    reportError(error);
}
