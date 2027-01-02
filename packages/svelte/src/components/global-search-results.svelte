<script module lang="ts">
    // The palette's filter keeps a record's command whatever the user typed.
    export const RECORD_VALUE = 'record:';
</script>

<script lang="ts">
    import type { GlobalSearchResultGroup } from '@halogenhq/core';
    import CornerDownRightIcon from '@lucide/svelte/icons/corner-down-right';
    import ExternalLinkIcon from '@lucide/svelte/icons/external-link';
    import FileSearchIcon from '@lucide/svelte/icons/file-search';
    import ListIcon from '@lucide/svelte/icons/list';
    import CommandRow from '@/components/shell/command-row.svelte';
    import { CommandGroup } from '@/components/ui/command';
    import { useTranslator } from '@/lib/i18n';

    // A group per resource, in the server's order. A screen reader names an action with the record's title.
    let { groups, visit }: { groups: GlobalSearchResultGroup[]; visit: (url: string, newTab?: boolean) => void } =
        $props();
    const t = useTranslator();

    // A resource's group, or a global search provider's, which a resource's slug never matches.
    const sourceOf = (group: GlobalSearchResultGroup) => group.resource ?? `provider:${group.provider}`;
</script>

{#each groups as group (sourceOf(group))}
    <CommandGroup heading={group.label}>
        {#each group.results as result (result.url)}
            {const value = $derived(`${RECORD_VALUE}${sourceOf(group)}:${result.url}`)}
            {const details = $derived(
                (result.details ?? []).map((detail) => `${detail.label}: ${detail.value}`).join(' · '),
            )}
            <CommandRow {value} label={result.title} href={result.url} onSelect={() => visit(result.url)}>
                <FileSearchIcon />
                <span class="flex min-w-0 flex-1 flex-col">
                    <span class="truncate">{result.title}</span>
                    {#if details}<span class="truncate text-xs text-muted-foreground">{details}</span>{/if}
                </span>
            </CommandRow>
            {#each result.actions ?? [] as action (action.name)}
                <CommandRow
                    value={`${value}:${action.name}`}
                    label={`${action.label}: ${result.title}`}
                    aria-label={`${action.label}: ${result.title}`}
                    href={action.url}
                    onSelect={() => visit(action.url, action.openUrlInNewTab)}
                    class="ps-10"
                >
                    {#if action.openUrlInNewTab}
                        <ExternalLinkIcon />
                    {:else}
                        <CornerDownRightIcon class="rtl:rotate-180" />
                    {/if}
                    <span class="min-w-0 flex-1 truncate">{action.label}</span>
                </CommandRow>
            {/each}
        {/each}
        {#if group.allResultsUrl}
            {const url = $derived(group.allResultsUrl)}
            {const label = $derived(t('global_search.all_results', { label: group.label }))}
            <CommandRow value={`${RECORD_VALUE}${sourceOf(group)}:all`} {label} href={url} onSelect={() => visit(url)}>
                <ListIcon />
                <span class="min-w-0 flex-1 truncate">{label}</span>
            </CommandRow>
        {/if}
    </CommandGroup>
{/each}
