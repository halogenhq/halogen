import type { GlobalSearchResultGroup } from '@halogenhq/core';
import { CornerDownRightIcon, ExternalLinkIcon, FileSearchIcon } from 'lucide-react';
import { CommandGroup, CommandItem } from '@/components/ui/command';

/** The value of a record's command, which the palette's filter keeps whatever the user typed. */
export const RECORD_VALUE = 'record:';

/**
 * The records that the global search found, a Command group per resource under its navigation label, in the server's
 * order: each record's title, its details as `label: value` under it, and after it a command for each of its URL
 * actions, which a screen reader names with the record's title. Choosing a record or an action visits its URL.
 */
export function GlobalSearchResults({
    groups,
    visit,
}: {
    groups: GlobalSearchResultGroup[];
    visit: (url: string, newTab?: boolean) => void;
}) {
    return groups.map((group) => {
        // A resource's group, or a global search provider's, which a resource's slug never matches.
        const source = group.resource ?? `provider:${group.provider}`;
        return (
            <CommandGroup key={source} heading={group.label}>
                {group.results.map((result) => {
                    const value = `${RECORD_VALUE}${source}:${result.url}`;
                    const details = (result.details ?? [])
                        .map((detail) => `${detail.label}: ${detail.value}`)
                        .join(' · ');
                    return [
                        <CommandItem key={value} value={value} label={result.title} onSelect={() => visit(result.url)}>
                            <FileSearchIcon />
                            <span className="flex min-w-0 flex-1 flex-col">
                                <span className="truncate">{result.title}</span>
                                {details && <span className="truncate text-xs text-muted-foreground">{details}</span>}
                            </span>
                        </CommandItem>,
                        ...(result.actions ?? []).map((action) => (
                            <CommandItem
                                key={`${value}:${action.name}`}
                                value={`${value}:${action.name}`}
                                label={`${action.label}: ${result.title}`}
                                aria-label={`${action.label}: ${result.title}`}
                                onSelect={() => visit(action.url, action.shouldOpenUrlInNewTab)}
                                className="ps-8"
                            >
                                {action.shouldOpenUrlInNewTab ? (
                                    <ExternalLinkIcon />
                                ) : (
                                    <CornerDownRightIcon className="rtl:rotate-180" />
                                )}
                                <span className="min-w-0 flex-1 truncate">{action.label}</span>
                            </CommandItem>
                        )),
                    ];
                })}
            </CommandGroup>
        );
    });
}
