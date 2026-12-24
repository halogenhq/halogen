<script lang="ts">
    import type { ApprovalsWrite, ConversationMessage, ToolMessagePart } from '@halogenhq/core';
    import { blocksOf } from '@halogenhq/core/assistant';
    import { untrack } from 'svelte';
    import { ProposalCard } from '@/components/assistant/proposal-card';
    import { Bubble, BubbleContent } from '@/components/ui/bubble';
    import { Message as MessageRow, MessageContent } from '@/components/ui/message';
    import { useTranslator } from '@/lib/i18n';
    import AnswerText from './answer-text.svelte';
    import MessageSteps from './message-steps.svelte';

    // A message under a heading of its own: the user's text as typed, or the assistant's text as Markdown, a line for each
    // call, and one card for the proposals that wait. The card goes once it is answered, and the line that takes its place
    // takes the focus that nothing else holds, again as the run's stream draws the message anew, until the stream ends.
    let {
        message,
        reading = false,
        conversation,
        conversationsUrl,
        onAnswer,
    }: {
        message: ConversationMessage;
        // Whether its stream is being read, so that its text still grows.
        reading?: boolean;
        conversation?: string;
        conversationsUrl: string;
        onAnswer: (answers: ApprovalsWrite['answers']) => void;
    } = $props();

    const t = useTranslator();
    const blocks = $derived(blocksOf(message));
    const waiting = $derived(
        message.parts.filter(
            (part): part is ToolMessagePart => part.type === 'dynamic-tool' && part.state === 'approval-requested',
        ),
    );
    const running = $derived(reading || message.metadata.status === 'running');
    // A provider may end a step with no text and no call, as on a refusal that it drops, which would otherwise show nothing.
    const isEmpty = $derived(message.metadata.status === 'completed' && blocks.length === 0 && waiting.length === 0);

    const steps: (ReturnType<typeof MessageSteps> | null)[] = $state([]);
    let answered: string | null = null;
    function answer(answers: ApprovalsWrite['answers']) {
        answered = waiting[0].toolCallId;
        onAnswer(answers);
    }
    $effect(() => {
        void message;
        const call = answered;
        if (!reading) answered = null;
        if (call === null) return;
        const line = untrack(() => steps.map((run) => run?.answered(call)).find((found) => found));
        const focused = document.activeElement;
        if (line && (!focused || focused.contains(line))) line.focus();
    });
</script>

{#if message.role === 'user'}
    <MessageRow align="end" role="article">
        <MessageContent>
            <h3 class="sr-only">{t('assistant.you')}</h3>
            {#each blocks as block, index (index)}
                {#if block.type === 'text'}
                    <Bubble align="end" variant="muted">
                        <BubbleContent class="whitespace-pre-wrap">{block.text}</BubbleContent>
                    </Bubble>
                {/if}
            {/each}
        </MessageContent>
    </MessageRow>
{:else}
    <MessageRow role="article">
        <MessageContent class="gap-4">
            <h3 class="sr-only">{t('assistant.title')}</h3>
            {#each blocks as block, index (index)}
                <!-- Drawing Markdown reads the whole text, so drawing it as each word comes costs more the longer the
                answer grows, and a long one holds the page. The text shows as it comes, and as Markdown once it ends. -->
                {#if block.type === 'text' && reading && block.streaming}
                    <p class="whitespace-pre-wrap">{block.text}</p>
                {:else if block.type === 'text'}
                    <AnswerText text={block.text} />
                {:else}
                    <MessageSteps
                        bind:this={steps[index]}
                        calls={block.calls}
                        {running}
                        {conversation}
                        {conversationsUrl}
                    />
                {/if}
            {/each}
            {#if waiting.length > 0}
                <ProposalCard calls={waiting} onAnswer={answer} />
            {/if}
            {#if isEmpty}
                <p class="text-muted-foreground">{t('assistant.no_answer')}</p>
            {/if}
        </MessageContent>
    </MessageRow>
{/if}
