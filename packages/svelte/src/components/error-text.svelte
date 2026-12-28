<script lang="ts">
    import type { ErrorProps } from '@halogenhq/core';
    import { errorParts, type ErrorPart } from '@halogenhq/core/error-page';
    import { usePage } from '@inertiajs/svelte';
    import { useTranslator } from '@/lib/i18n';

    // Those of the page's own failure where it takes none.
    let { parts }: { parts?: ErrorPart[] } = $props();
    const page = usePage<Pick<ErrorProps, 'error' | 'denial' | 'requestId'>>();
    const t = useTranslator();
</script>

{#each parts ?? errorParts(t, page.props) as { text, isCode } (text)}
    {#if isCode}<code class="font-mono wrap-anywhere">{text}</code>{:else}{text}{/if}
{/each}
