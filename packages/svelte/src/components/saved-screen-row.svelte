<script lang="ts">
    import type { SavedScreen } from '@halogenhq/core';
    import { formatDate } from '@halogenhq/core/formatted-date';
    import { Link } from '@inertiajs/svelte';
    import PinIcon from '@lucide/svelte/icons/pin';
    import UsersIcon from '@lucide/svelte/icons/users';
    import { Item, ItemActions, ItemContent, ItemDescription, ItemTitle } from '@/components/ui/item';
    import { useFormattingLocale, useTimeZone } from '@/lib/format';
    import { useTranslator } from '@/lib/i18n';

    let { screen }: { screen: SavedScreen } = $props();
    const t = useTranslator();
    const id = $props.id();
    const locale = useFormattingLocale();
    const timeZone = useTimeZone();
    const updated = $derived(
        formatDate(screen.updatedAt, { format: 'since', locale: locale.current, timeZone: timeZone.current }),
    );
</script>

<Item size="sm">
    {#snippet render({ props })}
        <Link {...props} href={screen.url} aria-labelledby={`${id}-title`} aria-describedby={`${id}-meta`}>
            <!-- The meta wraps under a title that its row would squeeze. -->
            <ItemContent class="min-w-0 basis-48">
                <ItemTitle id={`${id}-title`}>{screen.title}</ItemTitle>
                {#if screen.description}<ItemDescription>{screen.description}</ItemDescription>{/if}
            </ItemContent>
            <ItemActions id={`${id}-meta`} class="flex-wrap gap-x-3 gap-y-1 text-xs text-muted-foreground">
                {#if screen.pinned}
                    <span class="flex items-center gap-1">
                        <PinIcon aria-hidden="true" class="size-3.5" />
                        {t('screens.pinned')}
                    </span>
                {/if}
                {#if screen.isOwn && screen.shared}
                    <span class="flex items-center gap-1">
                        <UsersIcon aria-hidden="true" class="size-3.5" />
                        {t('screens.shared')}
                    </span>
                {/if}
                {#if !screen.isOwn && screen.owner}<span>{screen.owner.name}</span>{/if}
                {#if updated}<time datetime={updated.machine} title={updated.full}>{updated.text}</time>{/if}
            </ItemActions>
        </Link>
    {/snippet}
</Item>
