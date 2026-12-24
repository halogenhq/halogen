<script lang="ts">
    import type { BuiltinComponent, FormStore } from '@halogenhq/core';
    import { sectionHeadings } from '@halogenhq/core/form-layout';
    import { untrack } from 'svelte';
    import TableOfContents from '@/components/layouts/table-of-contents.svelte';
    import { useFormSelector } from '@/lib/use-form-store.svelte';

    // A form whose sections sit beside each other in a row, from its flex's size, shows them all at once and hides it.
    // It stays in the form's chunk: a chunk of its own would cost Edit a request for about a kilobyte.
    let props: { store: FormStore } = $props();
    const store = untrack(() => props.store);
    const headings = useFormSelector(store, (form) => sectionHeadings(form.components, store, form.operation));
    const row = useFormSelector(store, (form) =>
        form.components.find(
            (component): component is Extract<BuiltinComponent, { component: 'Flex' }> =>
                component.component === 'Flex',
        ),
    );
</script>

<TableOfContents headings={headings.current} hiddenFrom={row.current ? (row.current.from ?? 'default') : undefined} />
