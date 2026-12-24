<script lang="ts">
    import type { FormField, FormStore } from '@halogenhq/core';
    import { untrack } from 'svelte';
    import { Button } from '@/components/patterns/button';
    import { Alert, AlertDescription } from '@/components/ui/alert';
    import { useTranslator } from '@/lib/i18n';
    import { useFormSelector } from '@/lib/use-form-store.svelte';
    import SuggestedValue from './suggested-value.svelte';

    // The value that the assistant suggests for the field, under it, until the user accepts or dismisses it.
    let { store, component, id }: { store: FormStore; component: FormField; id: string } = $props();
    const t = useTranslator();
    const suggestion = useFormSelector(
        untrack(() => store),
        () => store.getField(component.name).suggestion,
    );
</script>

{#if suggestion.current}
    <Alert id={`${id}-suggestion`} role="note" data-halogen-suggestion="" class="mt-2 gap-2">
        <AlertDescription>{t('forms.suggestion.label')}</AlertDescription>
        <SuggestedValue {component} value={suggestion.current.value} />
        <div class="flex gap-2">
            <Button type="button" size="sm" onclick={() => store.acceptSuggestion(component.name)}>
                {t('forms.suggestion.accept')}
            </Button>
            <Button type="button" variant="outline" size="sm" onclick={() => store.dismissSuggestion(component.name)}>
                {t('forms.suggestion.dismiss')}
            </Button>
        </div>
    </Alert>
{/if}
