import type { CustomFieldProps } from '@halogenhq/core';
import { Input } from '@halogenhq/react';
import type { StockStepperProps, StockStepperValue } from '../stock-stepper.schema';

export default function StockStepper(field: CustomFieldProps<StockStepperProps, StockStepperValue>) {
    return (
        <Input
            type="number"
            id={field.controlId}
            step={field.props.step}
            value={String(field.value ?? '')}
            disabled={field.disabled}
            aria-describedby={field.describedBy}
            aria-invalid={Boolean(field.error)}
            onBlur={field.onBlur}
            onChange={({ currentTarget: { valueAsNumber } }) =>
                field.onChange(Number.isNaN(valueAsNumber) ? null : valueAsNumber)
            }
        />
    );
}
