import { cellState, chartColor, type Color, type ResourceRecord } from '@halogenhq/core';
import { useState } from 'react';

// A cell that the user can't change reads as its choice, not as a select that does nothing.
export function ReadOnlyChoice({ label, swatch }: { label: string; swatch: Color | undefined }) {
    return (
        <span className="flex min-w-0 items-center gap-1.5">
            <Swatch color={swatch} />
            <span className="truncate">{label}</span>
        </span>
    );
}

// A choice that the user makes shows before the server colors it, so a swatch leaves with the value that it came with.
export function useSwatch(record: ResourceRecord, name: string, chosen: string) {
    const state = cellState(record, name);
    const [served, setServed] = useState({ state, chosen });
    if (state !== served.state) setServed({ state, chosen });
    return chosen === served.chosen ? state?.color : undefined;
}

export function Swatch({ color }: { color: Color | undefined }) {
    if (!color) return null;
    return (
        <span
            aria-hidden="true"
            className="size-2 shrink-0 rounded-[2px]"
            style={{ background: chartColor(color, 0) }}
        />
    );
}
