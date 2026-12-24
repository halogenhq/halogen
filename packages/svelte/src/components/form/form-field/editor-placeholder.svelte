<script lang="ts">
    import type { FieldBase } from '@halogenhq/core';
    import { FieldHeading } from '@/components/fields/field-label';
    import { Field } from '@/components/ui/field';
    import { Skeleton } from '@/components/ui/skeleton';
    import { useTranslator } from '@/lib/i18n';

    // As tall as the editor starts, with its toolbar's row.
    let { component, id }: { component: FieldBase; id: string } = $props();
    const t = useTranslator();
</script>

<Field>
    <FieldHeading {id} {component} />
    <div role="status" class="flex flex-col gap-2">
        <Skeleton class="h-9 rounded-lg" />
        <Skeleton class="min-h-38 rounded-lg" />
        <span class="sr-only">{t('forms.fields.editor.loading', { label: component.label })}</span>
    </div>
</Field>
