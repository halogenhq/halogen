<script lang="ts">
    import {
        canAddRule,
        newRule,
        type Group,
        type OrGroups,
        replaceItem,
        itemKey,
    } from '@halogenhq/core/query-builder';
    import XIcon from '@lucide/svelte/icons/x';
    import { Button } from '@/components/patterns/button';
    import { useTranslator } from '@/lib/i18n';
    import GroupEditor from './group-editor.svelte';
    import { changeAndFocus, type Context } from './items';

    // Any of the groups must hold, each one level deeper. A new one starts with a rule to fill in.
    let {
        groups,
        depth,
        context,
        onChange,
    }: { groups: OrGroups; depth: number; context: Context; onChange: (groups: OrGroups | null) => void } = $props();

    const t = useTranslator();
    const full = $derived(!canAddRule(context.builder, context.root));
    let list = $state<HTMLElement | null>(null);
    let addAlternative: HTMLElement | null = null;
    function hold(node: HTMLElement) {
        addAlternative = node;
        return () => (addAlternative = null);
    }

    function replace(index: number, group: Group) {
        onChange({ or: groups.or.map((current, at) => (at === index ? replaceItem(current, group) : current)) });
    }

    function remove(index: number) {
        const rest = groups.or.filter((_, at) => at !== index);
        if (rest.length === 0) return onChange(null);
        void changeAndFocus(
            () => onChange({ or: rest }),
            () => list,
            index,
            () => addAlternative,
        );
    }

    function add() {
        void changeAndFocus(
            () => onChange({ or: [...groups.or, [newRule(context.builder.constraints[0])]] }),
            () => list,
            groups.or.length,
        );
    }
</script>

<div class="flex flex-col gap-2 rounded-md border p-2" bind:this={list} data-query-item="">
    {#each groups.or as group, index (itemKey(group))}
        <div class="flex flex-col gap-2" data-query-item="">
            {#if index > 0}
                <span class="text-xs font-medium text-muted-foreground uppercase">
                    {t('table.filters.query_builder.or')}
                </span>
            {/if}
            <div class="flex items-start gap-2 border-s-2 ps-2">
                <div class="min-w-0 flex-1">
                    <GroupEditor {group} depth={depth + 1} {context} onChange={(next: Group) => replace(index, next)} />
                </div>
                <Button
                    type="button"
                    variant="ghost"
                    size="icon-sm"
                    aria-label={t('table.filters.query_builder.remove_group')}
                    onclick={() => remove(index)}
                >
                    <XIcon />
                </Button>
            </div>
        </div>
    {/each}
    <div class="flex flex-wrap gap-2">
        <Button {@attach hold} type="button" variant="ghost" size="sm" disabled={full} onclick={add}>
            {t('table.filters.query_builder.add_alternative')}
        </Button>
        <Button type="button" variant="ghost" size="sm" onclick={() => onChange(null)}>
            {t('table.filters.query_builder.remove_groups')}
        </Button>
    </div>
</div>
