<script module lang="ts">
    import type { ActionSize } from '@halogenhq/core';

    const sizes: Record<ActionSize, 'sm' | 'default' | 'lg'> = { xs: 'sm', sm: 'sm', md: 'default', lg: 'lg' };
</script>

<script lang="ts">
    import { errorId, type FieldProps, type ToggleButtons } from '@halogenhq/core';
    import { choiceLayout, gridColumns } from '@halogenhq/core/grid';
    import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
    import { toKey } from '@/components/fields/select-parts';
    import { FieldError, FieldSet } from '@/components/ui/field';
    import { ToggleGroup } from '@/components/ui/toggle-group';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';
    import { styleOf } from '@/lib/style';
    import { booleanOptions } from './boolean-options';
    import ToggleOption from './toggle-option.svelte';
    import { useParts } from './use-parts.svelte';

    let { id, component, value, error, disabled, onChange, onBlur, ariaDescribedBy }: FieldProps<ToggleButtons> =
        $props();
    const t = useTranslator();

    const options = $derived(component.options ?? (component.boolean ? booleanOptions(t) : []));
    const chosen = $derived(toKey(value));
    const pressed = $derived.by(() => {
        if (component.multiple) return Array.isArray(value) ? value.map(String) : [];
        return chosen === null ? [] : [chosen];
    });

    const layout = $derived(
        component.columns ? choiceLayout(gridColumns(component.columns), component.gridDirection) : null,
    );
    let group = $state<HTMLElement | null>(null);
    const parts = useParts(
        () => group,
        () => !!component.grouped && !layout,
    );
    const joined = $derived(!!component.grouped && !layout && !parts.current);
    const spacing = $derived(joined ? 0 : 2);
    const columns = $derived(parts.current?.columns);
    const style = $derived(
        styleOf({
            '--gap': String(spacing),
            ...(layout ? layout.style : columns ? { 'grid-template-columns': `repeat(${columns}, max-content)` } : {}),
        }),
    );

    function choose(next: string[]) {
        if (component.multiple) return onChange(next);
        const option = next.find((candidate) => candidate !== chosen) ?? next[0];
        if (option !== undefined) return onChange(component.boolean ? option === 'true' : option);
        if (component.nullable) onChange(null);
    }

    function holdGroup(element: HTMLElement) {
        group = element;
        return () => (group = null);
    }
</script>

<!-- A fieldset is at least as wide as its content, so without `min-w-0` the joined row would widen the field past its
column rather than part. -->
<FieldSet data-invalid={!!error} class="min-w-0">
    <FieldHeading {id} {component} legendId={`${id}-legend`} />
    <ToggleGroup
        {@attach holdGroup}
        {id}
        multiple={!!component.multiple}
        bind:value={() => pressed, (next) => choose(next ?? [])}
        {disabled}
        variant="outline"
        size={sizes[component.size ?? 'md']}
        {spacing}
        aria-labelledby={`${id}-legend`}
        aria-describedby={ariaDescribedBy}
        class={cn(
            !joined && 'flex-wrap',
            columns && 'grid',
            (component.fullWidth || layout) && 'w-full',
            // A phone's row fills its field, for the thumb.
            joined && 'max-sm:w-full',
            layout?.className,
            layout && 'gap-2',
        )}
        {style}
        onfocusout={onBlur}
    >
        {#each options as option (option.value)}
            <ToggleOption {component} {option} {joined} invalid={!!error} />
        {/each}
    </ToggleGroup>
    <FieldHelperText {id} {component} {value} />
    {#if error}<FieldError id={errorId(id)}>{error}</FieldError>{/if}
</FieldSet>
