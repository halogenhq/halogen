import { readJson, removeStorage, writeJson } from '@halogenhq/core';
import { PauseIcon, PlayIcon } from 'lucide-react';
import { controlSurface } from '@/components/fields/control-state';
import { Button } from '@/components/ui/button';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
import { useBrowserState } from '@/hooks/use-hydrated';
import { usePolling } from '@/hooks/use-polling';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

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

export function DataTablePolling({ interval, only, reset, toggle, storageKey, held }: Props) {
    const t = useTranslator();
    const [paused, setPaused] = useBrowserState(
        () => false,
        () => toggle && readJson(storageKey, 'text') === 'paused',
    );
    usePolling(interval, () => ({ only, reset }), !paused && !held);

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
