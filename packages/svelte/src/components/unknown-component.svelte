<script lang="ts">
    import { describeMissing, hasFailedModule } from '@halogenhq/core/registry';
    import { getContext } from 'svelte';
    import FailedNotice from '@/components/failed-notice.svelte';
    import { useTranslator } from '@/lib/i18n';
    import { usePanel } from '@/lib/panel-context.svelte';
    import { RETRY_HOST_PART } from '@/lib/registry';

    // `isBroken` means that the component's own code failed to load (see `describeMissing`).
    let { name, isBroken = false }: { name: string; isBroken?: boolean } = $props();
    const panel = usePanel();
    const t = useTranslator();
    const retry = getContext<(() => void) | undefined>(RETRY_HOST_PART);
    const modules = $derived(panel.current.assetModules ?? []);
</script>

{#snippet notice()}
    <p>{t('forms.unknown_component')} <code class="font-mono text-foreground">{name}</code></p>
    <p>{describeMissing(t, name, modules, isBroken)}</p>
{/snippet}

{#if retry && (isBroken || hasFailedModule(name, modules))}
    <FailedNotice {retry}>{@render notice()}</FailedNotice>
{:else}
    <div role="alert" class="rounded-lg border p-3 text-sm text-muted-foreground">{@render notice()}</div>
{/if}
