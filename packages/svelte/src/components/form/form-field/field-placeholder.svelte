<script lang="ts">
    import type { FieldComponent } from '@halogenhq/core';
    import { FieldHeading, useLabelInside } from '@/components/fields/field-label';
    import { ControlPlaceholder, LabelledPlaceholder } from '@/components/form/field-placeholder';
    import { Field } from '@/components/ui/field';
    import { Skeleton } from '@/components/ui/skeleton';
    import { styleOf } from '@/lib/style';

    let { component, id }: { component: FieldComponent; id: string } = $props();
    const labelInside = useLabelInside(() => component);
</script>

<Field>
    {#if labelInside.current && (component.component === 'Select' || component.component === 'DateTimePicker')}
        <LabelledPlaceholder label={component.label} />
    {:else}
        <FieldHeading {id} {component} />
        {#if component.component === 'Textarea'}
            <!-- As tall as the textarea's rows, which size the field until its content does. -->
            <Skeleton
                aria-hidden="true"
                class="rounded-lg text-base md:text-sm"
                style={styleOf({ height: `calc(${component.rows ?? 4}lh + 1rem + 2px)` })}
            />
        {:else}
            <ControlPlaceholder />
        {/if}
    {/if}
</Field>
