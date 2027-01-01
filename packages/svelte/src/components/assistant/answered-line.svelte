<script lang="ts">
    import type { ToolApproval } from '@halogenhq/core';
    import { namesItsRecord } from '@halogenhq/core/assistant';
    import UserRoundCheckIcon from '@lucide/svelte/icons/user-round-check';
    import UserRoundXIcon from '@lucide/svelte/icons/user-round-x';
    import { ProposalRecords } from '@/components/assistant/proposal-card';
    import { TraceCollapsible, TraceCollapsibleContent, TraceIcon, TraceLine, TraceTitle } from '@/components/ui/trace';
    import { useTranslator } from '@/lib/i18n';
    import LineTrigger from './line-trigger.svelte';

    // The user's answer to a proposal, which stays as one line once its card goes, and opens to the records that it named.
    let { approval }: { approval: ToolApproval } = $props();

    const t = useTranslator();
    const proposal = $derived(approval.descriptor);
    const opens = $derived.by(() => {
        const shown = proposal;
        return !!shown && shown.records.length > 0 && (!namesItsRecord(shown) || !!shown.records[0].description);
    });
    let line: HTMLElement | null = null;
    function hold(element: HTMLElement) {
        line = element;
        return () => (line = null);
    }
    export const element = () => line;
</script>

{#snippet words()}
    <TraceIcon>
        {#if approval.approved}<UserRoundCheckIcon />{:else}<UserRoundXIcon />{/if}
    </TraceIcon>
    <TraceTitle class="whitespace-normal">
        {t(approval.approved ? 'assistant.proposal.approved' : 'assistant.proposal.declined', {
            proposal: proposal!.summary,
        })}
    </TraceTitle>
{/snippet}

{#if proposal}
    {#if opens}
        <TraceCollapsible>
            <LineTrigger {@attach hold}><TraceLine>{@render words()}</TraceLine></LineTrigger>
            <TraceCollapsibleContent><ProposalRecords {proposal} /></TraceCollapsibleContent>
        </TraceCollapsible>
    {:else}
        <TraceLine class="outline-none" {@attach hold} tabindex={-1}>{@render words()}</TraceLine>
    {/if}
{/if}
