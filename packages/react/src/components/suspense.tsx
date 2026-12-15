import { Suspense as ReactSuspense, useLayoutEffect, type SuspenseProps } from 'react';

let loading = 0;
let loaded: (() => void)[] = [];

// Counts as loading while it is mounted: in a boundary's fallback, in an icon's placeholder, and beside anything else
// that waits for its code outside a boundary, such as the docs preview's toasts until `toast()` has added them.
export function Loading() {
    useLayoutEffect(() => {
        loading += 1;
        return () => {
            loading -= 1;
            if (loading === 0) for (const resolve of loaded.splice(0)) resolve();
        };
    }, []);
    return null;
}

// Every boundary of the renderer is this one, whose fallback counts as loading, so that the page knows when everything
// it draws has loaded (`whenLoaded`).
export function Suspense({ fallback, ...props }: SuspenseProps) {
    return (
        <ReactSuspense
            fallback={
                <>
                    {fallback}
                    <Loading />
                </>
            }
            {...props}
        />
    );
}

// Resolves once no `Loading` is mounted, or `undefined` when none is.
export function whenLoaded(): Promise<void> | undefined {
    return loading === 0 ? undefined : new Promise((resolve) => loaded.push(resolve));
}
