<script lang="ts">
    import { colorClass, type ApprovalsWrite, type ToolMessagePart } from '@halogenhq/core';
    import { Button } from '@/components/patterns/button';
    import { Card, CardContent } from '@/components/ui/card';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';
    import ProposalRecords from './proposal-records.svelte';
    import ProposalValues from './proposal-values.svelte';

    // The proposals of a step, which wait in the conversation, not in a modal, so that the page goes on working beside
    // them. Their words are the server's: what each writes in a line, its records with the line that tells each apart, each
    // field from its old value to the proposed one, the values that an action runs with, shown as text, and whether it can
    // be undone. A proposal's Approve and Decline are described by its line, which tells them from another proposal's.
    let { calls, onAnswer }: { calls: ToolMessagePart[]; onAnswer: (answers: ApprovalsWrite['answers']) => void } =
        $props();

    const t = useTranslator();
    const summaries = $props.id();
    // The step goes on once each of its proposals is answered, so a call's own answer waits for the others', and all of
    // them leave in one request.
    let decided = $state<Record<string, boolean>>({});
    const alone = $derived(calls.length === 1);
    const proposals = $derived(
        calls.flatMap(({ approval, toolCallId }, index) =>
            approval?.descriptor
                ? [{ key: toolCallId, id: approval.id, line: `${summaries}-${index}`, proposal: approval.descriptor }]
                : [],
        ),
    );

    function send(approved: (id: string) => boolean) {
        const [first, ...rest] = calls.map((call) => ({
            id: call.approval!.id,
            approved: approved(call.approval!.id),
        }));
        onAnswer([first, ...rest]);
    }
    function decide(id: string, approved: boolean) {
        decided[id] = approved;
        if (calls.every((call) => decided[call.approval!.id] !== undefined)) {
            send((answered) => decided[answered]);
        }
    }
</script>

<section class="p-px" aria-label={t('assistant.proposal.heading')}>
    <Card size="sm">
        {#each proposals as { key, id, line, proposal } (key)}
            <CardContent class="flex flex-col gap-2">
                <p class={cn('font-semibold', proposal.destructive && colorClass('danger', 'text'))} id={line}>
                    {proposal.summary}
                </p>
                <ProposalRecords {proposal} />
                <ProposalValues {proposal} />
                {#if proposal.undoable !== undefined}
                    <p class="text-muted-foreground">
                        {t(proposal.undoable ? 'assistant.proposal.undoable' : 'assistant.proposal.not_undoable')}
                    </p>
                {/if}
                {#if !alone}
                    <div class="flex gap-2">
                        {#each [true, false] as approved (String(approved))}
                            <Button
                                size="sm"
                                variant={decided[id] === approved ? 'default' : 'outline'}
                                aria-pressed={decided[id] === approved}
                                aria-describedby={line}
                                onclick={() => decide(id, approved)}
                            >
                                {t(approved ? 'assistant.proposal.approve' : 'assistant.proposal.decline')}
                            </Button>
                        {/each}
                    </div>
                {/if}
            </CardContent>
        {/each}
        <CardContent class="flex gap-2">
            <Button size="sm" aria-describedby={alone ? `${summaries}-0` : undefined} onclick={() => send(() => true)}>
                {t(alone ? 'assistant.proposal.approve' : 'assistant.proposal.approve_all')}
            </Button>
            <Button
                size="sm"
                variant="outline"
                aria-describedby={alone ? `${summaries}-0` : undefined}
                onclick={() => send(() => false)}
            >
                {t(alone ? 'assistant.proposal.decline' : 'assistant.proposal.decline_all')}
            </Button>
        </CardContent>
    </Card>
</section>
