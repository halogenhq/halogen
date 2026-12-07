import { CircleHelpIcon } from 'lucide-react';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';

/**
 * A column header's explanation, `headerTooltip` in its schema, which names its help button. It shows on hover and
 * focus, and a press opens and closes it, as on a touch screen, which has no hover (UI SDK's toggleable tooltip).
 */
export function DataTableHeaderTooltip({ text }: { text: string }) {
    return (
        <Tooltip toggleable type="label">
            <TooltipTrigger className="ms-1 inline-flex rounded-sm align-middle text-muted-foreground hover:text-foreground focus-visible:text-foreground focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring">
                <CircleHelpIcon className="size-3.5" aria-hidden />
            </TooltipTrigger>
            <TooltipContent>{text}</TooltipContent>
        </Tooltip>
    );
}
