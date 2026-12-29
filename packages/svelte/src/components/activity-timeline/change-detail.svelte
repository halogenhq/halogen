<script lang="ts">
    import type { ActivityChange } from '@halogenhq/core';
    import { changeParts, isLongChange } from '@halogenhq/core/activity';
    import ArrowRightIcon from '@lucide/svelte/icons/arrow-right';
    import { cn } from '@/lib/cn';
    import { useFormattingLocale } from '@/lib/format';
    import { useTranslator } from '@/lib/i18n';
    import ChangeDisclosure from './change-disclosure.svelte';
    import ChangeValue from './change-value.svelte';
    import PartsOfChange from './parts-of-change.svelte';

    // What a change says under its field's label. `only` is the one side that an added or a removed item has.
    let { change, only }: { change: ActivityChange; only?: 'old' | 'new' } = $props();
    const t = useTranslator();
    const locale = useFormattingLocale();
    const parts = $derived(change.masked ? undefined : changeParts(change, t, locale.current));
</script>

{#snippet before()}
    {#if only !== 'new'}
        <del class={cn('min-w-0 text-muted-foreground', only ? 'no-underline' : 'decoration-muted-foreground/60')}>
            <ChangeValue {change} value={change.old} />
        </del>
    {/if}
{/snippet}

{#snippet after()}
    {#if only !== 'old'}
        <ins class="min-w-0 no-underline"><ChangeValue {change} value={change.new} /></ins>
    {/if}
{/snippet}

{#if change.masked}
    <span class="text-muted-foreground italic">{t('activity.changed')}</span>
{:else if parts}
    <PartsOfChange {parts} />
{:else if isLongChange(change)}
    <ChangeDisclosure label={t('activity.show_change')}>
        {@render before()}
        {@render after()}
    </ChangeDisclosure>
{:else}
    <span class="flex flex-wrap items-center gap-x-2 gap-y-1">
        {@render before()}
        {#if !only}
            <ArrowRightIcon aria-hidden="true" class="size-3.5 text-muted-foreground rtl:rotate-180" />
        {/if}
        {@render after()}
    </span>
{/if}
