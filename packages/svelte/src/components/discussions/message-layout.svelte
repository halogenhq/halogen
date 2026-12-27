<script lang="ts">
    import type { DiscussionMessage } from '@halogenhq/core';
    import { formatDate } from '@halogenhq/core/formatted-date';
    import type { Snippet } from 'svelte';
    import { useFormattingLocale, useTimeZone } from '@/lib/format';
    import { useTranslator } from '@/lib/i18n';

    // What a user's message and an answer of the assistant have in common.
    let {
        label,
        message,
        avatar,
        heading,
        children,
    }: { label: string; message: DiscussionMessage; avatar: Snippet; heading: Snippet; children: Snippet } = $props();

    const t = useTranslator();
    const locale = useFormattingLocale();
    const timeZone = useTimeZone();
    const date = $derived(
        formatDate(message.createdAt, { format: 'since', locale: locale.current, timeZone: timeZone.current }),
    );
</script>

<article
    class="flex scroll-m-4 gap-3 rounded-md outline-offset-4"
    data-message={message.id}
    tabindex="-1"
    aria-label={label}
>
    {@render avatar()}
    <div class="min-w-0 flex-1">
        <p class="flex flex-wrap items-baseline gap-x-2 text-sm">
            <span>{@render heading()}</span>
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
        {@render children()}
    </div>
</article>
