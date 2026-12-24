<script lang="ts">
    import type { ScreenPartView } from '@halogenhq/core';
    import InfoIcon from '@lucide/svelte/icons/info';
    import { Alert, AlertDescription } from '@/components/ui/alert';
    import ScreenDataPart from './screen-data-part.svelte';
    import ScreenText from './screen-text.svelte';

    let { part, index, place }: { part: ScreenPartView; index: number; place: 'page' | 'answer' } = $props();
</script>

{#if part.type === 'text'}
    <ScreenText text={part.text ?? ''} />
{:else if part.type === 'notice'}
    <!-- Part of the page from the start, so nothing announces it. -->
    <Alert role="note"><InfoIcon aria-hidden="true" /> <AlertDescription>{part.text}</AlertDescription></Alert>
{:else}
    <ScreenDataPart {part} {index} {place} />
{/if}
