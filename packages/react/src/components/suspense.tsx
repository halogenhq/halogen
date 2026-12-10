import { Suspense as ReactSuspense, useLayoutEffect, type SuspenseProps } from 'react';

let loading = 0;
let loaded: (() => void)[] = [];

/**
 * Counts as loading for as long as it is mounted: in a boundary's fallback, which shows until the boundary's code
 * loads, and in an icon's placeholder.
 */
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

/**
 * React's `Suspense`, whose fallback counts as loading (`Loading`), so that the page knows when everything it draws has
 * loaded (`whenLoaded`). Every boundary of the renderer is one.
 */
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

/**
 * A promise that resolves once nothing that the page draws is loading, as a boundary's fallback or an icon's
 * placeholder shows, or `undefined` when nothing is.
 */
export function whenLoaded(): Promise<void> | undefined {
    return loading === 0 ? undefined : new Promise((resolve) => loaded.push(resolve));
}
