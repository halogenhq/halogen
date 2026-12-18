'use client';

import { sidePanelHandle } from '@halogenhq/core/side-panel';
import { createParts } from '@ui-sdk/react/primitive';
import { useTranslator } from '@/lib/i18n';

const parts = createParts(sidePanelHandle, { root: 'div' });

// The edge between the page and the side panel, which the pointer drags and the arrow keys move. A chunk of its own,
// which only an open panel loads.
export function SidePanelHandle({
    width,
    panel,
    onWidthChange,
    onWidthCommit,
}: {
    width: number;
    // The panel's element ID, which the handle sizes.
    panel: string;
    onWidthChange: (width: number) => void;
    onWidthCommit: (width: number) => void;
}) {
    const t = useTranslator();
    return (
        <parts.Root
            width={width}
            onWidthChange={onWidthChange}
            onWidthCommit={onWidthCommit}
            aria-label={t('layout.resize_side_panel')}
            aria-controls={panel}
            className="absolute inset-y-0 -start-1 z-10 w-2 cursor-col-resize touch-none outline-none after:absolute after:inset-y-0 after:start-1 after:w-px after:bg-transparent hover:after:bg-ring focus-visible:after:bg-ring"
        />
    );
}
