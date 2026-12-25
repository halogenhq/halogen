<script lang="ts">
    import type { Conversation } from '@halogenhq/core';
    import { formatDate } from '@halogenhq/core/formatted-date';
    import EllipsisIcon from '@lucide/svelte/icons/ellipsis';
    import { Button } from '@/components/patterns/button';
    import {
        DropdownMenu,
        DropdownMenuContent,
        DropdownMenuGroup,
        DropdownMenuItem,
        DropdownMenuTrigger,
    } from '@/components/ui/dropdown-menu';
    import { useFormattingLocale, useTimeZone } from '@/lib/format';
    import { useTranslator } from '@/lib/i18n';

    let {
        conversation,
        isCurrent,
        onOpen,
        onRename,
        onDelete,
    }: {
        conversation: Conversation;
        isCurrent: boolean;
        onOpen: () => void;
        onRename: () => void;
        onDelete: () => void;
    } = $props();

    const t = useTranslator();
    const locale = useFormattingLocale();
    const timeZone = useTimeZone();
    const used = $derived(
        formatDate(conversation.lastMessageAt, {
            format: 'since',
            locale: locale.current,
            timeZone: timeZone.current,
        }),
    );
</script>

<li class="flex items-center gap-0.5" data-item="">
    <Button
        class="h-auto min-w-0 flex-1 flex-col items-start gap-0 px-2 py-1.5 text-start font-normal whitespace-normal aria-[current=true]:bg-muted"
        variant="ghost"
        aria-current={isCurrent || undefined}
        onclick={onOpen}
    >
        <span class="line-clamp-2 wrap-anywhere">{conversation.title}</span>
        {#if conversation.status}
            <span class="text-xs text-muted-foreground">
                {t(conversation.status === 'running' ? 'assistant.state.working' : 'assistant.state.waiting')}
            </span>
        {:else if used}
            <time class="text-xs text-muted-foreground" datetime={used.machine} title={used.full}>{used.text}</time>
        {/if}
    </Button>
    <DropdownMenu>
        <DropdownMenuTrigger>
            {#snippet render({ props, state, children })}
                <Button
                    variant="ghost"
                    size="icon-sm"
                    aria-label={t('table.actions.open_for', { title: conversation.title })}
                    {...props}
                >
                    {@render children?.(state)}
                </Button>
            {/snippet}
            <EllipsisIcon aria-hidden="true" />
        </DropdownMenuTrigger>
        <DropdownMenuContent class="w-auto min-w-40" align="end">
            <DropdownMenuGroup>
                <DropdownMenuItem onclick={onRename}>{t('screens.rename')}</DropdownMenuItem>
                <DropdownMenuItem variant="destructive" onclick={onDelete}>{t('actions.delete')}</DropdownMenuItem>
            </DropdownMenuGroup>
        </DropdownMenuContent>
    </DropdownMenu>
</li>
