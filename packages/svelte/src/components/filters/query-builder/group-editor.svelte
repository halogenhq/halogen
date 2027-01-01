<script lang="ts">
    import {
        canAddRule,
        canNest,
        isOr,
        newRule,
        type Group,
        type OrGroups,
        type Rule,
        replaceItem,
        itemKey,
    } from '@halogenhq/core/query-builder';
    import { Button } from '@/components/patterns/button';
    import { useTranslator } from '@/lib/i18n';
    import { changeAndFocus, type Context } from './items';
    import OrEditor from './or-editor.svelte';
    import RuleEditor from './rule-editor.svelte';

    let {
        group,
        depth,
        context,
        onChange,
    }: { group: Group; depth: number; context: Context; onChange: (group: Group) => void } = $props();

    const t = useTranslator();
    const builder = $derived(context.builder);
    const first = $derived(builder.constraints[0]);
    const full = $derived(!canAddRule(builder, context.root));
    const nests = $derived(canNest(builder, depth) && !group.some(isOr));

    let list = $state<HTMLElement | null>(null);
    let addRule: HTMLElement | null = null;
    function hold(node: HTMLElement) {
        addRule = node;
        return () => (addRule = null);
    }

    const change = (next: Group) => onChange(replaceItem(group, next));

    function add(item: Rule | OrGroups) {
        void changeAndFocus(
            () => change([...group, item]),
            () => list,
            group.length,
        );
    }

    function replace(index: number, item: Rule | OrGroups | null) {
        if (item) return change(group.map((current, at) => (at === index ? replaceItem(current, item) : current)));
        const rest = group.filter((_, at) => at !== index);
        void changeAndFocus(
            () => change(rest),
            () => list,
            index,
            () => addRule,
        );
    }
</script>

<div class="flex flex-col gap-2" bind:this={list}>
    {#each group as item, index (itemKey(item))}
        {#if isOr(item)}
            <OrEditor groups={item} {depth} {context} onChange={(next) => replace(index, next)} />
        {:else}
            <RuleEditor rule={item} constraints={builder.constraints} onChange={(next) => replace(index, next)} />
        {/if}
    {/each}
    {#if first}
        <div class="flex flex-wrap items-center gap-2">
            <Button
                {@attach hold}
                type="button"
                variant="outline"
                size="sm"
                disabled={full}
                onclick={() => add(newRule(first))}
            >
                {t('table.filters.query_builder.add_rule')}
            </Button>
            {#if nests}
                <Button
                    type="button"
                    variant="ghost"
                    size="sm"
                    disabled={full}
                    onclick={() => add({ or: [[newRule(first)]] })}
                >
                    {t('table.filters.query_builder.add_or')}
                </Button>
            {/if}
            {#if full}
                <span class="text-sm text-muted-foreground">
                    {t('table.filters.query_builder.max_rules', { count: builder.maxRules })}
                </span>
            {/if}
        </div>
    {/if}
</div>
