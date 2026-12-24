<script lang="ts">
    import type { FormStore } from '@halogenhq/core';
    import { untrack } from 'svelte';
    import Banner from '@/components/patterns/banner.svelte';
    import { Button } from '@/components/patterns/button';
    import { useTranslator } from '@/lib/i18n';
    import { useFormSelector } from '@/lib/use-form-store.svelte';

    // What the form waits for the user to accept: Accept all writes every value but where the user edited the field
    // since its suggestion came.
    let { store }: { store: FormStore } = $props();
    const t = useTranslator();
    const count = useFormSelector(
        untrack(() => store),
        (form) => Object.keys(form.suggestions).length,
    );
</script>

{#if count.current > 0}
    <Banner>
        {t('forms.suggestions.waiting', { count: count.current })}
        {#snippet actions()}
            <Button type="button" size="sm" onclick={() => store.acceptSuggestions()}>
                {t('forms.suggestions.accept_all')}
            </Button>
            <Button type="button" variant="outline" size="sm" onclick={() => store.dismissSuggestions()}>
                {t('forms.suggestions.dismiss_all')}
            </Button>
        {/snippet}
    </Banner>
{/if}
