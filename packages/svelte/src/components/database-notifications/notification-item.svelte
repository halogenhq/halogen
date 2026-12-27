<script module lang="ts">
    import CircleCheckIcon from '@lucide/svelte/icons/circle-check';
    import CircleXIcon from '@lucide/svelte/icons/circle-x';
    import InfoIcon from '@lucide/svelte/icons/info';
    import TriangleAlertIcon from '@lucide/svelte/icons/triangle-alert';

    const statusIcons = {
        success: CircleCheckIcon,
        warning: TriangleAlertIcon,
        danger: CircleXIcon,
        info: InfoIcon,
    };
</script>

<script lang="ts">
    import { colorClass, type DatabaseNotification } from '@halogenhq/core';
    import { formatDate } from '@halogenhq/core/formatted-date';
    import MailIcon from '@lucide/svelte/icons/mail';
    import MailOpenIcon from '@lucide/svelte/icons/mail-open';
    import Trash2Icon from '@lucide/svelte/icons/trash-2';
    import type { ComponentProps } from 'svelte';
    import Icon from '@/components/icon.svelte';
    import NotificationActions from '@/components/notification-actions.svelte';
    import { NameTip, Tip } from '@/components/patterns/tip';
    import { cn } from '@/lib/cn';
    import { useFormattingLocale, useTimeZone } from '@/lib/format';
    import { useTranslator } from '@/lib/i18n';
    import QuietButton from './quiet-button.svelte';

    let {
        stored,
        panelPath,
        onMark,
        onRemove,
        onAction,
        onClose,
    }: {
        stored: DatabaseNotification;
        panelPath: string;
        onMark: () => void;
        onRemove: () => void;
        onAction: ComponentProps<typeof NotificationActions>['onAction'];
        onClose: () => void;
    } = $props();
    const t = useTranslator();
    const title = $props.id();
    const locale = useFormattingLocale();
    const timeZone = useTimeZone();
    const { notification, readAt } = $derived(stored);
    const date = $derived(
        formatDate(stored.createdAt, { format: 'since', locale: locale.current, timeZone: timeZone.current }),
    );
    const iconClass = $derived(
        cn('mt-0.5 size-5 shrink-0', colorClass(notification.iconColor ?? notification.status, 'text')),
    );
    const StatusIcon = $derived(statusIcons[notification.status]);
</script>

<li class="flex gap-3 border-b px-4 pt-3 pb-2">
    {#if notification.icon}
        <Icon name={notification.icon} class={iconClass} />
    {:else}
        <StatusIcon aria-hidden="true" class={iconClass} />
    {/if}
    <div class="min-w-0 flex-1">
        <div class="flex items-baseline gap-3">
            <!-- A long word, such as a URL, breaks rather than widening the drawer, which fills a phone's screen. -->
            <p id={title} class={cn('min-w-0 flex-1 text-sm wrap-anywhere', readAt ? 'font-normal' : 'font-semibold')}>
                {#if !readAt}<span class="sr-only">
                        {t('notifications.unread_label')}{' '}
                    </span>{/if}{notification.title}{#if !readAt}<span
                        aria-hidden="true"
                        class="ms-2 inline-block size-2 rounded-full bg-primary align-middle forced-colors:bg-[CanvasText]"
                    ></span>{/if}
            </p>
            {#if date}
                <Tip text={date.full}>
                    {#snippet render({ props })}
                        <time {...props} datetime={date.machine} class="shrink-0 text-xs text-muted-foreground">
                            {date.text}
                        </time>
                    {/snippet}
                </Tip>
            {/if}
        </div>
        {#if notification.bodyHtml}
            <!-- Rendered from Markdown and sanitized on the server. -->
            <div class="rich-content wrap-anywhere text-muted-foreground">{@html notification.bodyHtml}</div>
        {:else if notification.body}
            <p class="text-sm wrap-anywhere text-muted-foreground">{notification.body}</p>
        {/if}
        <div class="mt-1 flex items-center gap-4">
            <div
                role="group"
                aria-labelledby={title}
                class="flex min-w-0 flex-1 flex-wrap items-center gap-x-4 gap-y-1"
            >
                {#if notification.actions}
                    <NotificationActions actions={notification.actions} {panelPath} {onAction} {onClose} />
                {/if}
            </div>
            <!-- Each control names its notification, as the list repeats their labels. -->
            <div class="-me-1.5 flex shrink-0 gap-1">
                <NameTip name={readAt ? t('notifications.mark_as_unread') : t('notifications.mark_as_read')}>
                    {#snippet render({ props })}
                        <QuietButton {...props} aria-describedby={title} onclick={() => onMark()}>
                            {#if readAt}<MailIcon aria-hidden="true" />{:else}<MailOpenIcon aria-hidden="true" />{/if}
                        </QuietButton>
                    {/snippet}
                </NameTip>
                <NameTip name={t('notifications.remove')}>
                    {#snippet render({ props })}
                        <QuietButton {...props} aria-describedby={title} onclick={() => onRemove()}>
                            <Trash2Icon aria-hidden="true" />
                        </QuietButton>
                    {/snippet}
                </NameTip>
            </div>
        </div>
    </div>
</li>
