import { isPageVisit } from '@halogenhq/core';
import { router } from '@inertiajs/react';
import { useEffect } from 'react';

// What lies over the page closes as a link's visit starts, so that the tap shows the page, and as a write lands on
// another page. `close` keeps its identity from one render to the next.
export function useCloseOnVisit(isOpen: boolean, close: () => void) {
    useEffect(() => {
        if (!isOpen) return;
        const stops = [
            router.on('before', ({ detail: { visit } }) => {
                if (isPageVisit(visit)) close();
            }),
            router.on('navigate', close),
        ];
        return () => stops.forEach((stop) => stop());
    }, [isOpen, close]);
}
