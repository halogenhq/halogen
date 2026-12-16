import { useState, useSyncExternalStore, type Dispatch, type SetStateAction } from 'react';

const never = () => () => {};

// `false` while the server renders the page and while the browser takes its markup over, whose first render has to draw
// the same. `true` from the first render of a page that the browser draws alone.
export function useIsHydrated(): boolean {
    return useSyncExternalStore(
        never,
        () => true,
        () => false,
    );
}

// The state that the browser keeps, as `useState(read)`. A page that the server rendered starts from `rendered`, which
// the server knows, and takes the browser's once it has hydrated.
export function useBrowserState<T>(rendered: () => T, read: () => T): [T, Dispatch<SetStateAction<T>>] {
    const isHydrated = useIsHydrated();
    const [state, setState] = useState(() => (isHydrated ? read() : rendered()));
    const [wasHydrated, setWasHydrated] = useState(isHydrated);
    if (isHydrated !== wasHydrated) {
        setWasHydrated(isHydrated);
        setState(read());
    }
    return [state, setState];
}
