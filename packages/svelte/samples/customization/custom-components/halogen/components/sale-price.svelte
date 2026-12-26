<script lang="ts">
    import type { CustomFieldProps } from '@halogenhq/core';
    import { Button, Input, useFormContext, useFormSelector } from '@halogenhq/svelte';

    let field: CustomFieldProps<null, string> = $props();
    const form = useFormContext()!;
    const price = useFormSelector(form, ({ values }) => Number(values.price));
    const discount = $derived(
        price.current > 0 && field.value ? Math.round((1 - Number(field.value) / price.current) * 100) : 0,
    );

    function endSale() {
        field.onChange(null);
        form.set('sale_ends_at', null);
    }
</script>

<div class="flex items-center gap-2">
    <Input
        id={field.controlId}
        inputmode="decimal"
        value={field.value ?? ''}
        disabled={field.disabled}
        aria-describedby={field.describedBy}
        aria-invalid={Boolean(field.error)}
        onblur={() => field.onBlur?.()}
        oninput={(event) => field.onChange(event.currentTarget.value || null)}
    />
    <span>{discount}%</span>
    <Button type="button" variant="outline" disabled={field.disabled} onclick={endSale}>End sale</Button>
</div>
