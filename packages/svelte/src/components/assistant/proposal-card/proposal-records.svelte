<script module lang="ts">
    // The records that a card names before it counts the rest.
    const NAMED_RECORDS = 5;
</script>

<script lang="ts">
    import type { Proposal } from '@halogenhq/core';
    import { namesItsRecord } from '@halogenhq/core/assistant';
    import { Link } from '@inertiajs/svelte';
    import { useTranslator } from '@/lib/i18n';

    // A proposal's records, each with the first line that tells it apart, and how many more the approval writes. The one
    // record that the summary names keeps its line alone.
    let { proposal }: { proposal: Proposal } = $props();

    const t = useTranslator();
    const named = $derived(proposal.records.slice(0, NAMED_RECORDS));
    // The approval runs on every record that the proposal froze, so the card counts those it doesn't name.
    const unnamed = $derived((proposal.count ?? proposal.records.length) - named.length);
</script>

{#if named.length > 0}
    {#if namesItsRecord(proposal)}
        {#if named[0].description}
            <p class="text-muted-foreground">{named[0].description}</p>
        {/if}
    {:else}
        <!-- A gap between the links keeps each a 24 px target, which stacked lines of text aren't. -->
        <ul class="flex list-disc flex-col gap-2 ps-5">
            {#each named as record, index (index)}
                <li>
                    {#if record.url}
                        <Link class="underline underline-offset-4" href={record.url}>{record.title}</Link>
                    {:else}
                        {record.title}
                    {/if}
                    {#if record.description}
                        <p class="truncate text-muted-foreground">{record.description}</p>
                    {/if}
                </li>
            {/each}
            {#if unnamed > 0}
                <li class="text-muted-foreground">{t('assistant.proposal.more', { count: unnamed })}</li>
            {/if}
        </ul>
    {/if}
{/if}
