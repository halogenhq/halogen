<script module lang="ts">
    import type { RecordPeek } from '@halogenhq/core';
    import { router } from '@inertiajs/svelte';
    import { getJson } from '@/lib/http.svelte';

    // What each URL answered since the page's last response, so that a card that opens again asks nothing.
    const answers = new Map<string, Promise<RecordPeek>>();

    router.on('success', () => answers.clear());

    function read(url: string) {
        let answer = answers.get(url);
        if (!answer) {
            answer = getJson<RecordPeek>(url);
            answers.set(url, answer);
            answer.catch(() => answers.delete(url));
        }
        return answer;
    }
</script>

<script lang="ts">
    import type { Snippet } from 'svelte';
    import FileProps from '@/components/files/file-props.svelte';
    import InfolistRenderer from '@/components/infolist-renderer.svelte';
    import { useTranslator } from '@/lib/i18n';

    let { url, loading }: { url: string; loading: Snippet } = $props();
    const t = useTranslator();
</script>

{#await read(url)}
    {@render loading()}
{:then { infolist, states }}
    <FileProps value={null}>
        <InfolistRenderer {infolist} record={states.values} entryUrls={states.urls} />
    </FileProps>
{:catch}
    <p role="alert" class="text-sm text-muted-foreground">{t('peek.failed')}</p>
{/await}
