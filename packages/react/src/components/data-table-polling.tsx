import { readStorage, removeStorage, writeStorage } from '@halogenhq/core';
import { usePoll } from '@inertiajs/react';
import { PauseIcon, PlayIcon } from 'lucide-react';
import { useEffect, useState } from 'react';
import { Button } from '@/components/ui/button';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
import { useTranslator } from '@/lib/i18n';
import { useIsWriting } from '@/lib/writes';

type Props = {
    /** How often the list reloads, in milliseconds. */
    interval: number;
    /** The props that a reload asks for, and those of them that it replaces rather than joins. */
    only: string[];
    reset?: string[];
    /** Whether the viewer may pause the polling, which the browser keeps under `storageKey` (D22). */
    toggle: boolean;
    storageKey: string;
    /** Whether the list holds the polling back, as one that scrolls infinitely does past its first page. */
    held: boolean;
};

/**
 * The polling of a list, which reloads its records alone, so its query, and with it the selection, stays, and the
 * button that pauses and resumes it for a table with a polling toggle, an icon named and tooltipped by what it does. It
 * pauses while a save is in flight, which would otherwise race it for the save's toast (see `isWriting`).
 */
export function DataTablePolling({ interval, only, reset, toggle, storageKey, held }: Props) {
    const t = useTranslator();
    const [paused, setPaused] = useState(() => toggle && readStorage(storageKey) === 'paused');
    const writing = useIsWriting();
    const poll = usePoll(interval, { only, reset }, { autoStart: !paused && !held });
    useEffect(() => {
        if (writing || paused || held) poll.stop();
        else poll.start();
    }, [writing, paused, held]);

    if (!toggle) return null;
    const flip = () => {
        setPaused(!paused);
        if (paused) removeStorage(storageKey);
        else writeStorage(storageKey, 'paused');
    };
    const label = t(paused ? 'table.polling.resume' : 'table.polling.pause');
    return (
        <Tooltip>
            <TooltipTrigger render={<Button variant="outline" size="icon" aria-label={label} onClick={flip} />}>
                {paused ? <PlayIcon aria-hidden="true" /> : <PauseIcon aria-hidden="true" />}
            </TooltipTrigger>
            <TooltipContent>{label}</TooltipContent>
        </Tooltip>
    );
}
