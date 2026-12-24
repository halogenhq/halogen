<script lang="ts">
    import type { CustomFieldProps } from '@halogenhq/core';
    import type { StockStepperProps, StockStepperValue } from '../stock-stepper.schema';

    let field: CustomFieldProps<StockStepperProps, StockStepperValue> = $props();
</script>

<input
    id={field.id}
    type="number"
    step={field.component.props.step}
    value={field.value ?? ''}
    disabled={field.disabled}
    aria-describedby={field.ariaDescribedBy}
    aria-invalid={Boolean(field.error)}
    onblur={() => field.onBlur?.()}
    oninput={({ currentTarget: { valueAsNumber } }) =>
        field.onChange(Number.isNaN(valueAsNumber) ? null : valueAsNumber)}
/>
