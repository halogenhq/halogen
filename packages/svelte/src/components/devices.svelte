<script lang="ts">
    import type { DevicesState } from '@halogenhq/core';
    import DeviceRow from '@/components/devices/device-row.svelte';
    import LogOutOthers from '@/components/devices/log-out-others.svelte';
    import { sectionId } from '@/components/fields/section.svelte';
    import { Section } from '@/components/patterns/section';
    import { ItemGroup } from '@/components/ui/item';
    import { useTranslator } from '@/lib/i18n';

    // Where the user is logged in. A server that can't list the devices still logs the others out.
    let { state: devices }: { state: DevicesState } = $props();
    const t = useTranslator();
    const title = $derived(t('auth.devices.title'));
</script>

{#snippet footer()}
    {#if devices.logoutUrl}<LogOutOthers url={devices.logoutUrl} />{/if}
{/snippet}

<Section id={sectionId(title)} aside {title} footer={devices.logoutUrl ? footer : undefined}>
    {#if devices.items}
        <ItemGroup class="gap-4">
            {#each devices.items as device, index (index)}<DeviceRow {device} />{/each}
            {#if devices.more}
                <p class="text-sm text-muted-foreground">{t('auth.devices.more', { count: devices.more })}</p>
            {/if}
        </ItemGroup>
    {:else}
        <p class="text-sm text-muted-foreground">{t('auth.devices.others')}</p>
    {/if}
</Section>
