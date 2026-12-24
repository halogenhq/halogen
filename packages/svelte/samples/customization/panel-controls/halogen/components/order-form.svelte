<script lang="ts">
    import type { Component } from '@halogenhq/core';
    import { Button, FormRenderer, useFormSelector, useFormStore } from '@halogenhq/svelte';

    let { components }: { components: Component[] } = $props();

    const store = useFormStore(() => ({ components, operation: 'create' }));
    const processing = useFormSelector(store, (form) => form.processing);

    function submit(event: SubmitEvent) {
        event.preventDefault();
        store.submit('post', '/admin/orders');
    }
</script>

<form onsubmit={submit}>
    <FormRenderer {store} resourceUrl="/admin/orders" />
    <Button type="submit" disabled={processing.current}>Save</Button>
</form>
