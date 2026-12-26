<script module lang="ts">
    import { lazyPart } from '@/lib/lazy';

    // Loaded on the first page that shows code, since it brings CodeMirror.
    const CodeEntryContent = lazyPart(() => import('@/components/entries/code-entry.svelte'), 'CodeEntryContent');
</script>

<script lang="ts">
    import { inCurrency, isCustomEntry, ownCurrency, type CustomEntry, type EntryComponent } from '@halogenhq/core';
    import BrowserSuspense from '@/components/browser-suspense.svelte';
    import ColorEntryContent from '@/components/entries/color-entry.svelte';
    import FileEntryContent from '@/components/entries/file-entry.svelte';
    import IconEntryContent from '@/components/entries/icon-entry.svelte';
    import ImageEntryContent from '@/components/entries/image-entry.svelte';
    import KeyValueEntryContent from '@/components/entries/key-value-entry.svelte';
    import ProgressEntryContent from '@/components/entries/progress-entry.svelte';
    import { RepeatableEntryContent, type EntrySchema } from '@/components/entries/repeatable-entry';
    import SparklineEntryContent from '@/components/entries/sparkline-entry.svelte';
    import { TextEntryContent } from '@/components/entries/text-entry';
    import HostComponent from '@/components/host-component.svelte';
    import { Skeleton } from '@/components/ui/skeleton';

    let {
        component,
        value,
        values,
        nested,
        linked,
        schema,
    }: {
        component: EntryComponent | CustomEntry;
        value: unknown;
        values?: Readonly<Record<string, unknown>>;
        nested?: boolean;
        linked: boolean;
        schema?: EntrySchema;
    } = $props();
</script>

{#if isCustomEntry(component)}
    <HostComponent name={component.component} props={{ component, props: component.props, value }} />
{:else if component.component === 'TextEntry'}
    <TextEntryContent component={inCurrency(component, ownCurrency(values, component.name))} {value} {linked} />
{:else if component.component === 'IconEntry'}
    <IconEntryContent {component} {value} />
{:else if component.component === 'KeyValueEntry'}
    <KeyValueEntryContent {component} {value} />
{:else if component.component === 'FileEntry'}
    <FileEntryContent {component} {value} />
{:else if component.component === 'ImageEntry'}
    <ImageEntryContent {component} {value} />
{:else if component.component === 'ColorEntry'}
    <ColorEntryContent {component} {value} />
{:else if component.component === 'ProgressEntry'}
    <ProgressEntryContent {component} {value} {values} />
{:else if component.component === 'SparklineEntry'}
    <SparklineEntryContent {component} {value} />
{:else if component.component === 'CodeEntry'}
    <BrowserSuspense>
        <CodeEntryContent {component} {value} />
        {#snippet fallback()}<Skeleton aria-hidden="true" class="h-16 w-full" />{/snippet}
    </BrowserSuspense>
{:else if component.component === 'RepeatableEntry' && schema}
    <RepeatableEntryContent {component} {value} {nested} {schema} />
{/if}
