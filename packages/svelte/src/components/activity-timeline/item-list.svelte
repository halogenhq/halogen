<script module lang="ts">
    // The rest of a longer list waits behind a button.
    const SHOWN_ITEMS = 10;
    const ONLY = { changed: undefined, added: 'new', removed: 'old' } as const;
</script>

<script lang="ts">
    import type { ItemChange } from '@halogenhq/core/activity';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';
    import ChangeDetail from './change-detail.svelte';
    import ChangeDisclosure from './change-disclosure.svelte';
    import ItemList from './item-list.svelte';

    // The items under what each is named. `held` lists the items of one value, which no write added.
    let { items, held = false }: { items: ItemChange[]; held?: boolean } = $props();
    const t = useTranslator();
    const rest = $derived(items.slice(SHOWN_ITEMS));
</script>

{#if items.length > 0}
    <ul class="grid gap-2">
        {#each items.slice(0, SHOWN_ITEMS) as { kind, name, changes }, index (index)}
            <li class={cn('min-w-0', kind === 'removed' && 'text-muted-foreground')}>
                <p class="wrap-anywhere">
                    {held || kind === 'changed' ? name : t(`activity.items.${kind}`, { name })}
                </p>
                {#if changes.length > 0}
                    <dl class="mt-0.5 grid gap-0.5 border-s ps-3">
                        {#each changes as change (change.field)}
                            <div class="flex min-w-0 flex-wrap items-baseline gap-x-2">
                                <dt class="text-muted-foreground">{change.label}</dt>
                                <dd class="min-w-0"><ChangeDetail {change} only={ONLY[kind]} /></dd>
                            </div>
                        {/each}
                    </dl>
                {/if}
            </li>
        {/each}
    </ul>
{/if}
{#if rest.length > 0}
    <ChangeDisclosure label={t('activity.items.more', { count: rest.length })}>
        <ItemList items={rest} {held} />
    </ChangeDisclosure>
{/if}
