import type { EntryStates, Infolist } from '@halogenhq/core';
import { ChevronRightIcon } from 'lucide-react';
import { disclosureToggle } from '@/components/fields/control-state';
import { Button } from '@/components/patterns/button';
import { InfolistRenderer } from '@/components/infolist-renderer';
import { Skeleton } from '@/components/ui/skeleton';
import { cn } from '@/lib/cn';
import { useJson } from '@/lib/http';
import { useTranslator } from '@/lib/i18n';

type ExpansionProps = {
    id: string;
    infolist: Infolist;
    // The list's resource, under which the record's `expansion` answers the row's entries.
    url: string;
    recordKey: string;
    title: string;
};

// The entries' states load from the record's `expansion` endpoint as the row expands, which leaves the page as it is.
export function RowExpansion({ id, infolist, url, recordKey, title }: ExpansionProps) {
    const t = useTranslator();
    const { data: states, error } = useJson<EntryStates>(`${url}/${encodeURIComponent(recordKey)}/expansion`);

    return (
        <div id={id} data-without-click="" className="px-3 py-4 whitespace-normal">
            {states ? (
                <InfolistRenderer infolist={infolist} record={states.values} entryUrls={states.urls} />
            ) : error !== undefined ? (
                <p role="alert" className="text-sm text-muted-foreground">
                    {t('table.expand.failed')}
                </p>
            ) : (
                <div role="status" aria-label={t('table.expand.loading', { title })} className="flex flex-col gap-2">
                    <Skeleton className="h-4 w-1/4" />
                    <Skeleton className="h-4 w-3/4" />
                </div>
            )}
        </div>
    );
}

type ExpandToggleProps = {
    expanded: boolean;
    controls: string;
    title: string;
    onToggle: () => void;
    // A card's first line, which the toggle keeps to, as the card's actions beside it do.
    inline?: boolean;
};

export function ExpandToggle({ expanded, controls, title, onToggle, inline }: ExpandToggleProps) {
    const t = useTranslator();
    return (
        <Button
            type="button"
            variant="ghost"
            iconOnly
            size="sm"
            className={cn(disclosureToggle, inline && 'relative hit-area size-6')}
            aria-expanded={expanded}
            aria-controls={controls}
            aria-label={t(expanded ? 'table.expand.hide' : 'table.expand.show', { title })}
            onClick={onToggle}
        >
            <ChevronRightIcon
                aria-hidden
                className={cn(
                    'transition-transform duration-(--duration-fast)',
                    expanded ? 'rotate-90' : 'rtl:rotate-180',
                )}
            />
        </Button>
    );
}
