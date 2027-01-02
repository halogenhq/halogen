<script lang="ts">
    import type { Device } from '@halogenhq/core';
    import { formatDate } from '@halogenhq/core/formatted-date';
    import MonitorIcon from '@lucide/svelte/icons/monitor';
    import SmartphoneIcon from '@lucide/svelte/icons/smartphone';
    import { Badge } from '@/components/ui/badge';
    import { Item, ItemContent, ItemDescription, ItemMedia, ItemTitle } from '@/components/ui/item';
    import { useFormattingLocale, useTimeZone } from '@/lib/format';
    import { useTranslator } from '@/lib/i18n';

    let { device }: { device: Device } = $props();
    const t = useTranslator();
    const locale = useFormattingLocale();
    const timeZone = useTimeZone();
    const active = $derived(
        device.isCurrent
            ? null
            : formatDate(device.lastActiveAt, { format: 'since', locale: locale.current, timeZone: timeZone.current }),
    );
    const name = $derived.by(() => {
        const { browser, system } = device;
        if (!browser && !system) return t('auth.devices.unknown');
        if (!system) return browser ?? '';
        return t('auth.devices.name', { browser: browser ?? t('auth.devices.unknown_browser'), system });
    });
</script>

<Item role="listitem" class="items-start gap-3 border-0 p-0">
    <ItemMedia variant="icon" class="text-muted-foreground">
        {#if device.kind === 'mobile'}
            <SmartphoneIcon aria-hidden="true" />
        {:else}
            <MonitorIcon aria-hidden="true" />
        {/if}
    </ItemMedia>
    <ItemContent class="min-w-0">
        <ItemTitle class="flex-wrap">
            {name}
            {#if device.isCurrent}<Badge variant="outline">{t('auth.devices.current')}</Badge>{/if}
        </ItemTitle>
        <ItemDescription class="wrap-anywhere">
            <bdi>{device.ipAddress}</bdi>{device.ipAddress && active ? ' · ' : ''}
            {#if active}
                <time datetime={active.machine} title={active.full}>
                    {t('auth.devices.last_active', { time: active.text })}
                </time>
            {/if}
        </ItemDescription>
    </ItemContent>
</Item>
