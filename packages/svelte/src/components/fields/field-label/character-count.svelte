<script lang="ts">
    import { characterCount } from '@halogenhq/core';
    import type { FormDataConvertible } from '@inertiajs/core';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';

    // Turns red past the field's length.
    let { component, value }: { component: { component?: string; maxLength?: number | null }; value?: unknown } =
        $props();
    const t = useTranslator();
    const max = $derived(component.maxLength);
    const count = $derived(characterCount(component, value as FormDataConvertible));
</script>

<span
    dir={max == null ? undefined : 'ltr'}
    class={cn('ms-auto shrink-0 tabular-nums', max != null && count > max && 'text-destructive')}
>
    {max == null ? t('forms.fields.character_count', { count }) : t('forms.fields.character_count_max', { count, max })}
</span>
