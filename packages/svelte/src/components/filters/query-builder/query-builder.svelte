<script lang="ts">
    import { sameJson } from '@halogenhq/core';
    import type { FilterOf } from '@halogenhq/core/filters';
    import { completeRules, readGroup, writeGroup, type Group } from '@halogenhq/core/query-builder';
    import { untrack } from 'svelte';
    import type { FilterProps } from '@/components/filters/filter-select';
    import { useTranslator } from '@/lib/i18n';
    import GroupEditor from './group-editor.svelte';

    // The filter's value holds the rules that say enough to filter, while the builder keeps the others as the user writes
    // them.
    let { filter: builder, value, labelId, onChange }: FilterProps<FilterOf<'QueryBuilder'>> = $props();

    const t = useTranslator();
    let group = $state.raw(untrack(() => readGroup(value)));
    // What the builder last sent, so that the value coming back from the list keeps the rules still being written.
    let sent = untrack(() => value);
    let seen = sent;
    $effect.pre(() => {
        const next = value;
        const isKnown = sameJson(next, seen) || sameJson(next, sent);
        seen = next;
        if (isKnown) return;
        sent = next;
        group = readGroup(next);
    });

    function update(next: Group) {
        group = next;
        const written = writeGroup(completeRules(next, builder.constraints));
        if (sameJson(written, sent)) return;
        sent = written;
        onChange(written);
    }
</script>

<div class="flex flex-col gap-2" role="group" aria-labelledby={labelId}>
    {#if group.length === 0}
        <p class="text-sm text-muted-foreground">{t('table.filters.query_builder.empty')}</p>
    {/if}
    <GroupEditor {group} depth={1} context={{ builder, root: group }} onChange={update} />
</div>
