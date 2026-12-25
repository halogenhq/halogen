<script lang="ts">
    import { retryHostPart } from '@halogenhq/core/registry';
    import { setContext, type Snippet } from 'svelte';
    import ErrorBoundary from '@/components/error-boundary.svelte';
    import FailedNotice from '@/components/failed-notice.svelte';
    import { useTranslator } from '@/lib/i18n';
    import { usePanel } from '@/lib/panel-context.svelte';
    import { forgetFailedComponent, RETRY_HOST_PART } from '@/lib/registry';

    // What a host's component throws stays in its place, with a way to try it again.
    let { name, children }: { name: string; children: Snippet } = $props();
    const t = useTranslator();
    const panel = usePanel();
    let tries = $state(0);

    // Loads again what failed of the component's code.
    setContext(RETRY_HOST_PART, () => {
        forgetFailedComponent(name);
        void retryHostPart(name, panel.current.assetModules ?? []).then(() => tries++);
    });
</script>

<ErrorBoundary resetKey={name}>
    {#key tries}{@render children()}{/key}
    {#snippet fallback(retry)}
        <FailedNotice {retry}>
            <p>{t('errors.component_threw')} <code class="font-mono text-foreground">{name}</code></p>
            <p>{t('errors.descriptions.component_threw')}</p>
        </FailedNotice>
    {/snippet}
</ErrorBoundary>
