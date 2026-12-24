import type { CustomFieldProps } from '@halogenhq/core';
import type { StockStepperProps, StockStepperValue } from '../stock-stepper.schema';

export default function StockStepper(field: CustomFieldProps<StockStepperProps, StockStepperValue>) {
    return (
        <input
            type="number"
            id={field.id}
            step={field.component.props.step}
            value={field.value ?? ''}
            disabled={field.disabled}
            aria-describedby={field.ariaDescribedBy}
            aria-invalid={Boolean(field.error)}
            onBlur={field.onBlur}
            onChange={({ currentTarget: { valueAsNumber } }) =>
                field.onChange(Number.isNaN(valueAsNumber) ? null : valueAsNumber)
            }
        />
    );
}
