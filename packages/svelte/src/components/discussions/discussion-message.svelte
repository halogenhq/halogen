<script lang="ts">
    import type { DiscussionMessage } from '@halogenhq/core';
    import { formatDate } from '@halogenhq/core/formatted-date';
    import DOMPurify from 'dompurify';
    import type { Snippet } from 'svelte';
    import { useFormattingLocale, useTimeZone } from '@/lib/format';
    import { useTranslator } from '@/lib/i18n';
    import AuthorAvatar from './author-avatar.svelte';
    import MessageActions from './message-actions.svelte';

    // A message of a discussion: its author, when it was posted and whether it was edited, and its Markdown as the server
    // rendered and sanitized it, which DOMPurify sanitizes once more before it reaches the page. A deleted message keeps
    // its place among its replies, without its text.
    let {
        message,
        canReply = false,
        hasActions = false,
        onReply,
        onEdit,
        onDelete,
        editor,
    }: {
        message: DiscussionMessage;
        canReply?: boolean;
        // Shows the message's actions, whose events its place answers.
        hasActions?: boolean;
        onReply?: () => void;
        onEdit?: () => void;
        onDelete?: () => void;
        // The message's editor, in place of its text while the reader edits it.
        editor?: Snippet;
    } = $props();

    const t = useTranslator();
    const locale = useFormattingLocale();
    const timeZone = useTimeZone();
    const date = $derived(
        formatDate(message.createdAt, { format: 'since', locale: locale.current, timeZone: timeZone.current }),
    );
    const html = $derived(DOMPurify.sanitize(message.bodyHtml));
    const name = $derived(
        message.isOwn ? t('discussions.you') : (message.author?.name ?? t('discussions.former_user')),
    );
    // A panel may name its user with more in brackets, such as their role.
    const parts = $derived(/^(.*?)(\s*\([^()]*\))?$/s.exec(name)!);
</script>

<article class="flex gap-3" aria-label={name}>
    <AuthorAvatar author={message.author} />
    <div class="min-w-0 flex-1">
        <p class="flex flex-wrap items-baseline gap-x-2 text-sm">
            <span>
                <span class="font-semibold">{parts[1]}</span><span class="text-muted-foreground">{parts[2]}</span>
            </span>
            {#if date}
                <time
                    class="text-xs text-muted-foreground"
                    datetime={date.machine}
                    title={date.full}
                    data-allow-mismatch
                >
                    {date.text}
                </time>
            {/if}
            {#if message.editedAt && !message.deleted}
                <span class="text-xs text-muted-foreground">({t('discussions.edited')})</span>
            {/if}
        </p>
        {#if editor}
            {@render editor()}
        {:else if message.deleted}
            <p class="text-sm text-muted-foreground italic">{t('discussions.deleted')}</p>
        {:else}
            <!-- Rendered from Markdown and sanitized on the server, and sanitized again here. -->
            <div class="rich-content text-sm wrap-anywhere">{@html html}</div>
        {/if}
        {#if !editor && !message.deleted && hasActions}
            <MessageActions {message} {canReply} {onReply} {onEdit} {onDelete} />
        {/if}
    </div>
</article>
