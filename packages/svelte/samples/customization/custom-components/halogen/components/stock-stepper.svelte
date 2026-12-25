<script lang="ts">
    import type { CustomFieldProps } from '@halogenhq/core';
    import { Input } from '@halogenhq/svelte';
    import type { StockStepperProps, StockStepperValue } from '../stock-stepper.schema';

    let field: CustomFieldProps<StockStepperProps, StockStepperValue> = $props();
</script>

<Input
    id={field.id}
    type="number"
    step={field.component.props.step}
    value={String(field.value ?? '')}
    disabled={field.disabled}
    aria-describedby={field.ariaDescribedBy}
    aria-invalid={Boolean(field.error)}
    onblur={() => field.onBlur?.()}
    oninput={({ currentTarget: { valueAsNumber } }) =>
        field.onChange(Number.isNaN(valueAsNumber) ? null : valueAsNumber)}
/>
