<script lang="ts">
    import type { CustomFieldProps } from '@halogenhq/core';
    import { Input } from '@halogenhq/svelte';
    import type { StockStepperProps, StockStepperValue } from '../stock-stepper.schema';

    let field: CustomFieldProps<StockStepperProps, StockStepperValue> = $props();
</script>

<Input
    id={field.controlId}
    type="number"
    step={field.props.step}
    value={String(field.value ?? '')}
    disabled={field.disabled}
    aria-describedby={field.describedBy}
    aria-invalid={Boolean(field.error)}
    onblur={() => field.onBlur?.()}
    oninput={({ currentTarget: { valueAsNumber } }) =>
        field.onChange(Number.isNaN(valueAsNumber) ? null : valueAsNumber)
    }
/>
