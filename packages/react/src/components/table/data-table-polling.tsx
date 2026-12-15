import { readJson, removeStorage, writeJson } from '@halogenhq/core';
import { usePoll } from '@inertiajs/react';
import { PauseIcon, PlayIcon } from 'lucide-react';
import { useEffect, useState } from 'react';
import { controlSurface } from '@/components/fields/control-state';
import { Button } from '@/components/ui/button';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { useIsWriting } from '@/lib/writes';

type Props = {
    // In milliseconds.
    interval: number;
    only: string[];
    // The props of `only` that a reload replaces rather than joins.
    reset?: string[];
    // The browser keeps the viewer's pause under `storageKey` (D22).
    toggle: boolean;
    storageKey: string;
    // As a list that scrolls infinitely holds it back past its first page.
    held: boolean;
};

// Polling pauses while a save is in flight, which it would otherwise race for the save's toast (see `isWriting`).
export function DataTablePolling({ interval, only, reset, toggle, storageKey, held }: Props) {
    const t = useTranslator();
    const [paused, setPaused] = useState(() => toggle && readJson(storageKey, 'text') === 'paused');
    const writing = useIsWriting();
    const { start, stop } = usePoll(interval, { only, reset }, { autoStart: !paused && !held });
    useEffect(() => {
        if (writing || paused || held) stop();
        else start();
    }, [writing, paused, held, start, stop]);

    if (!toggle) return null;
    const flip = () => {
        setPaused(!paused);
        if (paused) removeStorage(storageKey);
        else writeJson(storageKey, 'paused', 'text');
    };
    const label = t(paused ? 'table.polling.resume' : 'table.polling.pause');
    return (
        <Tooltip>
            <TooltipTrigger
                render={
                    <Button
                        variant="outline"
                        size="icon"
                        className={cn('size-control', controlSurface)}
                        aria-label={label}
                        onClick={flip}
                    />
                }
            >
                {paused ? <PlayIcon aria-hidden="true" /> : <PauseIcon aria-hidden="true" />}
            </TooltipTrigger>
            <TooltipContent>{label}</TooltipContent>
        </Tooltip>
    );
}
