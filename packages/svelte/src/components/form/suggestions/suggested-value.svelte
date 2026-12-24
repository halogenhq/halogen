<script module lang="ts">
    import { valueChunk } from '@/components/form/form-chunks';
    import { lazyPart } from '@/lib/lazy';

    const FieldValue = lazyPart(valueChunk, 'FieldValue');
    const AnswerText = lazyPart(() => import('@/components/entries/rich-text/answer-text.svelte'), 'AnswerText');
</script>

<script lang="ts">
    import { isBuiltin, isPresented, type FormField } from '@halogenhq/core';
    import BrowserSuspense from '@/components/browser-suspense.svelte';
    import Suspense from '@/components/suspense.svelte';

    // The model wrote the value, and a record that it read may have told it what to write, so Markdown and rich text
    // draw as its answers do, which loads nothing from another site, rather than as the field's own value.
    let { component, value }: { component: FormField; value: unknown } = $props();
    const text = $derived(typeof value === 'string' ? value : JSON.stringify(value));
    const presented = $derived(
        isBuiltin(component) && isPresented(component) ? { ...component, hiddenLabel: true } : undefined,
    );
</script>

{#if !presented}
    <p>{text}</p>
{:else if presented.component === 'MarkdownEditor' || presented.component === 'RichEditor'}
    <BrowserSuspense><AnswerText source={text} /></BrowserSuspense>
{:else}
    <Suspense><FieldValue component={presented} {value} /></Suspense>
{/if}
