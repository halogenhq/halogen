<script lang="ts">
    import type { ErrorProps } from '@halogenhq/core';
    import { errorParts, type FailedPage } from '@halogenhq/core/error-page';
    import { usePage } from '@inertiajs/svelte';
    import { useTranslator } from '@/lib/i18n';

    // The page's own failure where it takes none.
    let { failed }: { failed?: FailedPage } = $props();
    const page = usePage<ErrorProps>();
    const t = useTranslator();
</script>

{#each errorParts(t, failed ?? page.props) as { text, isCode } (text)}
    {#if isCode}<code class="font-mono wrap-anywhere">{text}</code>{:else}{text}{/if}
{/each}
