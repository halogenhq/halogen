import type { Component } from '@halogenhq/core';
import { Button, FormRenderer, useFormSelector, useFormStore } from '@halogenhq/react';

export function OrderForm({ components }: { components: Component[] }) {
    const store = useFormStore({ components, operation: 'create' });
    const processing = useFormSelector(store, (form) => form.processing);

    return (
        <form
            onSubmit={(event) => {
                event.preventDefault();
                store.submit('post', '/admin/orders');
            }}
        >
            <FormRenderer store={store} resourceUrl="/admin/orders" />
            <Button type="submit" disabled={processing}>
                Save
            </Button>
        </form>
    );
}
