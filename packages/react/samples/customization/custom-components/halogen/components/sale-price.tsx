import type { CustomFieldProps } from '@halogenhq/core';
import { Button, Input, useFormContext, useFormSelector } from '@halogenhq/react';

export default function SalePrice(field: CustomFieldProps<null, string>) {
    const form = useFormContext()!;
    const price = useFormSelector(form, ({ values }) => Number(values.price));
    const discount = price > 0 && field.value ? Math.round((1 - Number(field.value) / price) * 100) : 0;

    function endSale() {
        field.onChange(null);
        form.set('sale_ends_at', null);
    }

    return (
        <div className="flex items-center gap-2">
            <Input
                id={field.controlId}
                inputMode="decimal"
                value={field.value ?? ''}
                disabled={field.disabled}
                aria-describedby={field.describedBy}
                aria-invalid={Boolean(field.error)}
                onBlur={field.onBlur}
                onChange={(event) => field.onChange(event.currentTarget.value || null)}
            />
            <span>{discount}%</span>
            <Button type="button" variant="outline" disabled={field.disabled} onClick={endSale}>
                End sale
            </Button>
        </div>
    );
}
