<script module lang="ts">
    import { lazyPart } from '@/lib/lazy';

    const AnswerText = lazyPart(() => import('@/components/entries/rich-text/answer-text.svelte'), 'AnswerText');
</script>

<script lang="ts">
    import type { DiscussionAnswer, DiscussionMessage } from '@halogenhq/core';
    import { answerReads } from '@halogenhq/core/discussions';
    import MessageSquareTextIcon from '@lucide/svelte/icons/message-square-text';
    import { Button } from '@/components/patterns/button';
    import Spinner from '@/components/patterns/spinner.svelte';
    import Suspense from '@/components/suspense.svelte';
    import { useTranslator } from '@/lib/i18n';
    import { useLocale } from '@/lib/panel-context.svelte';
    import ConfirmDelete from './confirm-delete.svelte';
    import DeletedMessage from './deleted-message.svelte';
    import MessageLayout from './message-layout.svelte';

    // An answer of the assistant's, with who asked for it and what it was made of. Whoever asked and the moderators stop
    // one that runs. One that failed is its asker's alone, who tries again or removes it.
    let {
        message,
        answer,
        onDelete,
        onAskAgain,
    }: {
        message: DiscussionMessage;
        answer: DiscussionAnswer;
        onDelete?: () => void;
        onAskAgain?: () => void;
    } = $props();

    const t = useTranslator();
    const locale = useLocale();
    let confirming = $state(false);
    const name = $derived(message.author?.name ?? t('discussions.former_user'));
    const askedBy = $derived(
        message.isOwn ? t('discussions.assistant.asked_by_you') : t('discussions.assistant.asked_by', { name }),
    );
    const canDelete = $derived(onDelete && message.canDelete);
</script>

<MessageLayout label={`${t('assistant.title')}, ${askedBy}`} {message}>
    {#snippet avatar()}
        <span class="flex size-8 shrink-0 items-center justify-center rounded-full border text-muted-foreground">
            <MessageSquareTextIcon class="size-4" aria-hidden="true" />
        </span>
    {/snippet}
    {#snippet heading()}
        <span class="font-semibold">{t('assistant.title')}</span><span class="text-muted-foreground">, {askedBy}</span>
    {/snippet}
    {#if message.deleted}
        <DeletedMessage />
    {:else if answer.status === 'running'}
        <p class="flex items-center gap-2 text-sm text-muted-foreground">
            <Spinner />
            {message.isOwn ? t('discussions.assistant.answering_you') : t('discussions.assistant.answering', { name })}
        </p>
        {#if canDelete}
            <div class="-ms-2 mt-1 flex flex-wrap gap-1">
                <Button variant="ghost" size="xs" onclick={onDelete}>{t('assistant.stop')}</Button>
            </div>
        {/if}
    {:else if answer.status === 'failed'}
        <p class="text-sm">{t('discussions.assistant.failed')}</p>
        <div class="-ms-2 mt-1 flex flex-wrap gap-1">
            {#if onAskAgain}
                <Button variant="ghost" size="xs" onclick={onAskAgain}>{t('assistant.try_again')}</Button>
            {/if}
            {#if canDelete}
                <Button variant="ghost" size="xs" onclick={onDelete}>{t('discussions.assistant.remove')}</Button>
            {/if}
        </div>
    {:else}
        <div class="text-sm wrap-anywhere">
            <Suspense>
                <AnswerText source={message.body ?? ''} />
                {#snippet fallback()}<p class="whitespace-pre-wrap">{message.body}</p>{/snippet}
            </Suspense>
        </div>
        {#if answer.read}
            <p class="mt-1 text-xs text-muted-foreground">{answerReads(answer.read, locale.current.language, t)}</p>
        {/if}
        {#if canDelete}
            <div class="-ms-2 mt-1 flex flex-wrap gap-1">
                {#if confirming}
                    <ConfirmDelete id={message.id} {onDelete} onCancel={() => (confirming = false)} />
                {:else}
                    <Button variant="ghost" size="xs" data-message-action="delete" onclick={() => (confirming = true)}>
                        {t('discussions.delete')}
                    </Button>
                {/if}
            </div>
        {/if}
    {/if}
</MessageLayout>
