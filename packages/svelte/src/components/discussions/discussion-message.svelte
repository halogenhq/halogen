<script lang="ts">
    import type { DiscussionMessage } from '@halogenhq/core';
    import DOMPurify from 'dompurify';
    import type { Snippet } from 'svelte';
    import { useTranslator } from '@/lib/i18n';
    import AuthorAvatar from './author-avatar.svelte';
    import DeletedMessage from './deleted-message.svelte';
    import DiscussionAnswer from './discussion-answer.svelte';
    import MessageActions from './message-actions.svelte';
    import MessageLayout from './message-layout.svelte';

    // A message of a discussion: its author, when it was posted and whether it was edited, and its Markdown as the server
    // rendered and sanitized it, which DOMPurify sanitizes once more before it reaches the page. A deleted message keeps
    // its place among its replies, without its text. One with an `answer` is the assistant's.
    let {
        message,
        canReply = false,
        hasActions = false,
        isMuted,
        onReply,
        onEdit,
        onDelete,
        onMute,
        onAskAgain,
        editor,
    }: {
        message: DiscussionMessage;
        canReply?: boolean;
        // Shows the message's actions, whose events its place answers.
        hasActions?: boolean;
        // Whether the reader muted the thread that the message starts, where its replies notify them.
        isMuted?: boolean;
        onReply?: () => void;
        onEdit?: () => void;
        onDelete?: () => void;
        onMute?: () => void;
        // Asks the assistant once more for an answer that failed.
        onAskAgain?: () => void;
        // The message's editor, in place of its text while the reader edits it.
        editor?: Snippet;
    } = $props();

    const t = useTranslator();
    const html = $derived(DOMPurify.sanitize(message.bodyHtml));
    const name = $derived(
        message.isOwn ? t('discussions.you') : (message.author?.name ?? t('discussions.former_user')),
    );
    // A panel may name its user with more in brackets, such as their role.
    const parts = $derived(/^(.*?)(\s*\([^()]*\))?$/s.exec(name)!);
</script>

{#if message.answer}
    <DiscussionAnswer {message} answer={message.answer} {onDelete} {onAskAgain} />
{:else}
    <MessageLayout label={name} {message}>
        {#snippet avatar()}<AuthorAvatar author={message.author} />{/snippet}
        {#snippet heading()}
            <span class="font-semibold">{parts[1]}</span><span class="text-muted-foreground">{parts[2]}</span>
        {/snippet}
        {#if editor}
            {@render editor()}
        {:else if message.deleted}
            <DeletedMessage />
        {:else}
            <!-- Rendered from Markdown and sanitized on the server, and sanitized again here. -->
            <div class="rich-content text-sm wrap-anywhere">{@html html}</div>
        {/if}
        {#if !editor && hasActions && (!message.deleted || isMuted !== undefined)}
            <MessageActions
                {message}
                canReply={canReply && !message.deleted}
                {isMuted}
                {onReply}
                {onEdit}
                {onDelete}
                {onMute}
            />
        {/if}
    </MessageLayout>
{/if}
