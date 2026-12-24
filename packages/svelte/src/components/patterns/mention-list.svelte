<script lang="ts">
    import {
        TriggerMenuContent,
        TriggerMenuEmpty,
        TriggerMenuItem,
        TriggerMenuList,
        TriggerMenuStatus,
        type TriggerMenuDataItem,
    } from '@ui-sdk/svelte/trigger-menu';
    import { useTranslator } from '@/lib/i18n';

    // The suggestions of a Trigger Menu, such as the users an `@` mentions: a polite status that says how many match or
    // that they load, in the panel's language, and the list at the caret, in the top layer, drawn as the registry draws a
    // menu. The menu above it holds the triggers and the editor.
    let { label, empty }: { label: string; empty: string } = $props();
    const t = useTranslator();
</script>

<TriggerMenuStatus class="sr-only">
    {#snippet children(state)}
        {state.loading ? t('controls.pending') : state.count > 0 ? t('controls.results', { count: state.count }) : ''}
    {/snippet}
</TriggerMenuStatus>
<TriggerMenuContent
    align="start"
    sideOffset={4}
    class="max-h-(--available-height) min-w-48 overflow-y-auto rounded-lg bg-popover p-1 text-sm text-popover-foreground shadow-md ring-1 ring-foreground/10 outline-none"
>
    <TriggerMenuEmpty class="px-1.5 py-1 text-muted-foreground">
        {#snippet children(state)}
            {#if state.empty}{state.loading ? t('controls.pending') : empty}{/if}
        {/snippet}
    </TriggerMenuEmpty>
    <TriggerMenuList aria-label={label} class="aria-busy:opacity-60">
        {#snippet children(state)}
            {#each state.items as TriggerMenuDataItem[] as item (item.value)}
                <TriggerMenuItem
                    value={item.value}
                    label={item.label}
                    class="cursor-default rounded-md px-1.5 py-1 select-none data-disabled:opacity-50 data-highlighted:bg-accent data-highlighted:text-accent-foreground"
                >
                    {item.label}
                </TriggerMenuItem>
            {/each}
        {/snippet}
    </TriggerMenuList>
</TriggerMenuContent>
