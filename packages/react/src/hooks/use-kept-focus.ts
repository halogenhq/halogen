import { takeBackFocus } from '@halogenhq/core/table';
import { useEffect, useLayoutEffect, useRef, type RefObject } from 'react';

// React takes the elements out before any effect of the commit runs, so the list notes where its focus is as it moves.
// Its tools change with `isBare`, and an empty list's own controls give way to the loading rows.
export function useKeptFocus(list: RefObject<HTMLElement | null>, isBare: boolean, isEmpty: boolean) {
    const held = useRef<EventTarget | null>(null);
    useEffect(() => {
        const region = list.current;
        const note = (event: FocusEvent) => {
            held.current = event.target;
        };
        region?.addEventListener('focusin', note);
        return () => region?.removeEventListener('focusin', note);
    }, [list]);
    useLayoutEffect(() => takeBackFocus(list.current, held.current), [list, isBare, isEmpty]);
}
