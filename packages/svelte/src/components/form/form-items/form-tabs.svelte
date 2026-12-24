<script module lang="ts">
    import { chunks } from '@/components/form/form-chunks';
    import { lazyPart } from '@/lib/lazy';

    const TabsLayout = lazyPart(chunks.Tabs, 'TabsLayout');
</script>

<script lang="ts">
    import type { BuiltinComponent, Component } from '@halogenhq/core';
    import { tabCount } from '@halogenhq/core/form-layout';
    import { untrack } from 'svelte';
    import type { FormContext } from '@/components/form/form-field';
    import Suspense from '@/components/suspense.svelte';
    import { useFormSelector } from '@/lib/use-form-store.svelte';
    import LaidOut from './laid-out.svelte';
    import LayoutPlaceholder from './layout-placeholder.svelte';
    import { isTab, useFormParts } from './use-form-parts.svelte';

    let { component, context }: { component: Extract<BuiltinComponent, { component: 'Tabs' }>; context: FormContext } =
        $props();
    const inner = $derived((component.contained ?? true) ? { ...context, nested: true } : context);
    const parts = useFormParts(
        () => component.children as Component[],
        isTab,
        () => context,
    );
    const counts = useFormSelector(
        untrack(() => context.store),
        (form) => parts.current.map(({ part }) => tabCount(part, form.values)),
    );
    const tabs = $derived(
        parts.current.map(({ part, errors }, index) => ({ tab: part, errors, count: counts.current[index] })),
    );
</script>

<Suspense>
    <TabsLayout {component} {tabs}>
        {#snippet tab(shown)}<LaidOut components={shown.children} columns={shown.columns} context={inner} />{/snippet}
    </TabsLayout>
    {#snippet fallback()}<LayoutPlaceholder />{/snippet}
</Suspense>
