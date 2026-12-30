<script module lang="ts">
    import type { ApprovalsWrite, ConversationMessageWrite } from '@halogenhq/core';
</script>

<script lang="ts">
    import { showsProgress } from '@halogenhq/core/assistant';
    import SquarePenIcon from '@lucide/svelte/icons/square-pen';
    import { onMount } from 'svelte';
    import Composer from '@/components/assistant/composer.svelte';
    import ConversationHistory from '@/components/assistant/conversation-history.svelte';
    import Message from '@/components/assistant/message.svelte';
    import StateLine from '@/components/assistant/state-line.svelte';
    import { useConversation } from '@/components/assistant/use-conversation.svelte';
    import { Button } from '@/components/patterns/button';
    import Spinner from '@/components/patterns/spinner.svelte';
    import { NameTip } from '@/components/patterns/tip';
    import Portal from '@/components/portal.svelte';
    import {
        MessageScroller,
        MessageScrollerContent,
        MessageScrollerItem,
        MessageScrollerViewport,
        useMessageScroller,
    } from '@/components/ui/message-scroller';
    import { Trace, TraceIcon, TraceLine, TraceTitle } from '@/components/ui/trace';
    import { useTranslator } from '@/lib/i18n';
    import { usePanel } from '@/lib/panel-context.svelte';
    import AssistantStart from './assistant-start.svelte';
    import { useAnnouncements } from './use-announcements.svelte';

    let { tools, onComposer }: { tools?: HTMLElement | null; onComposer: (focus: (() => void) | null) => void } =
        $props();

    const t = useTranslator();
    const panel = usePanel();
    const conversationsUrl = $derived(panel.current.assistant?.conversationsUrl ?? '');
    const opened = useConversation(() => conversationsUrl);
    const { session } = opened;
    const conversation = $derived(opened.conversation.current);
    const messages = $derived(conversation.messages);
    const reading = $derived(conversation.reading);
    const last = $derived(messages.at(-1));
    const status = $derived(last?.role === 'assistant' ? last.metadata.status : undefined);
    const working = $derived(reading || status === 'running');
    useAnnouncements(
        () => last,
        () => working,
    );

    let composer = $state.raw<ReturnType<typeof Composer>>();
    const focusComposer = () => composer?.focus();
    onMount(() => {
        onComposer(focusComposer);
        return () => onComposer(null);
    });
    const { scrollToEnd } = useMessageScroller();

    const line = $derived({
        status,
        working,
        error: conversation.error,
        waiting: conversation.waiting,
        failure: conversation.failure,
        onRetry: retry,
    });
    function retry() {
        const text = [...messages].reverse().find((message) => message.role === 'user');
        const part = text?.parts.find((each) => each.type === 'text');
        focusComposer();
        scrollToEnd();
        if (part?.type === 'text') void session.send(part.text);
    }
    function startOver() {
        focusComposer();
        opened.restart();
    }
    function ask(text: string) {
        focusComposer();
        void session.send(text);
    }
    function send(text: string, context: ConversationMessageWrite['context']) {
        scrollToEnd();
        void session.send(text, context);
    }
    function answer(answers: ApprovalsWrite['answers']) {
        scrollToEnd();
        void session.answer(answers);
    }
</script>

<div class="flex min-h-0 flex-1 flex-col" data-halogen-assistant="">
    {#if tools}
        <Portal to={tools}>
            {#if messages.length > 0}
                <NameTip name={t('assistant.new')}>
                    {#snippet render({ props, state, children })}
                        <Button
                            variant="ghost"
                            size="icon-sm"
                            disabled={reading}
                            focusableWhenDisabled
                            {...props}
                            onclick={startOver}
                        >
                            {@render children?.(state)}
                        </Button>
                    {/snippet}
                    <SquarePenIcon aria-hidden="true" />
                </NameTip>
            {/if}
            <ConversationHistory
                {conversationsUrl}
                current={conversation.conversation?.id}
                {focusComposer}
                onOpen={opened.open}
                onDeleted={opened.restart}
            />
        </Portal>
    {/if}
    <div class="flex min-h-0 flex-1 flex-col">
        {#if messages.length > 0}
            <MessageScroller>
                <MessageScrollerViewport aria-label={t('assistant.messages')}>
                    <MessageScrollerContent class="p-4" aria-live="off">
                        {#each messages as message, index (message.id)}
                            <MessageScrollerItem messageId={message.id}>
                                <Message
                                    {message}
                                    reading={reading && index === messages.length - 1}
                                    conversation={conversation.conversation?.id}
                                    {conversationsUrl}
                                    onAnswer={answer}
                                />
                            </MessageScrollerItem>
                        {/each}
                        {#if working && !showsProgress(last)}
                            <MessageScrollerItem>
                                <Trace>
                                    <TraceLine status="running">
                                        <TraceIcon><Spinner /></TraceIcon>
                                        <TraceTitle>{t('assistant.state.working')}</TraceTitle>
                                    </TraceLine>
                                </Trace>
                            </MessageScrollerItem>
                        {/if}
                        <MessageScrollerItem><StateLine {...line} /></MessageScrollerItem>
                    </MessageScrollerContent>
                </MessageScrollerViewport>
            </MessageScroller>
        {:else}
            {#if !opened.opening}
                <AssistantStart onAsk={ask} />
            {/if}
            <div class="px-4"><StateLine {...line} /></div>
        {/if}
    </div>
    <Composer bind:this={composer} {status} {reading} onSend={send} onStop={() => void session.stop()} />
</div>
