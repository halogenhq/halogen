import type { GlobalSearchResultGroup } from '@halogenhq/core';
import { CornerDownRightIcon, ExternalLinkIcon, FileSearchIcon, ListIcon } from 'lucide-react';
import { CommandRow } from '@/components/shell/command-row';
import { CommandGroup } from '@/components/ui/command';
import { useTranslator } from '@/lib/i18n';

// The palette's filter keeps a record's command whatever the user typed.
export const RECORD_VALUE = 'record:';

// A group per resource, in the server's order. A screen reader names an action with the record's title.
export function GlobalSearchResults({
    groups,
    visit,
}: {
    groups: GlobalSearchResultGroup[];
    visit: (url: string, newTab?: boolean) => void;
}) {
    const t = useTranslator();
    return groups.map((group) => {
        // A resource's group, or a global search provider's, which a resource's slug never matches.
        const source = group.resource ?? `provider:${group.provider}`;
        const { allResultsUrl } = group;
        const allResults = t('global_search.all_results', { label: group.label });
        return (
            <CommandGroup key={source} heading={group.label}>
                {group.results.map((result) => {
                    const value = `${RECORD_VALUE}${source}:${result.url}`;
                    const details = (result.details ?? [])
                        .map((detail) => `${detail.label}: ${detail.value}`)
                        .join(' · ');
                    return [
                        <CommandRow
                            key={value}
                            value={value}
                            label={result.title}
                            href={result.url}
                            onSelect={() => visit(result.url)}
                        >
                            <FileSearchIcon />
                            <span className="flex min-w-0 flex-1 flex-col">
                                <span className="truncate">{result.title}</span>
                                {details && <span className="truncate text-xs text-muted-foreground">{details}</span>}
                            </span>
                        </CommandRow>,
                        ...(result.actions ?? []).map((action) => (
                            <CommandRow
                                key={`${value}:${action.name}`}
                                value={`${value}:${action.name}`}
                                label={`${action.label}: ${result.title}`}
                                aria-label={`${action.label}: ${result.title}`}
                                href={action.url}
                                onSelect={() => visit(action.url, action.openUrlInNewTab)}
                                className="ps-10"
                            >
                                {action.openUrlInNewTab ? (
                                    <ExternalLinkIcon />
                                ) : (
                                    <CornerDownRightIcon className="rtl:rotate-180" />
                                )}
                                <span className="min-w-0 flex-1 truncate">{action.label}</span>
                            </CommandRow>
                        )),
                    ];
                })}
                {allResultsUrl && (
                    <CommandRow
                        value={`${RECORD_VALUE}${source}:all`}
                        label={allResults}
                        href={allResultsUrl}
                        onSelect={() => visit(allResultsUrl)}
                    >
                        <ListIcon />
                        <span className="min-w-0 flex-1 truncate">{allResults}</span>
                    </CommandRow>
                )}
            </CommandGroup>
        );
    });
}
