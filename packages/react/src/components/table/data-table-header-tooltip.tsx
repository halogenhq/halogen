import { CircleHelpIcon } from 'lucide-react';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';

// A press opens and closes the tooltip too, as on a touch screen, which has no hover (UI SDK's toggleable tooltip).
export function DataTableHeaderTooltip({ text, tabIndex }: { text: string; tabIndex?: number }) {
    return (
        <Tooltip toggleable type="label">
            <TooltipTrigger
                tabIndex={tabIndex}
                className="ms-1 inline-flex rounded-sm align-middle text-muted-foreground hover:text-foreground focus-visible:text-foreground focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring"
            >
                <CircleHelpIcon className="size-3.5" aria-hidden />
            </TooltipTrigger>
            <TooltipContent>{text}</TooltipContent>
        </Tooltip>
    );
}
