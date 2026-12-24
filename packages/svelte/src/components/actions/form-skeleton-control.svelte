<script lang="ts">
    import { isBuiltin, type Component } from '@halogenhq/core';
    import { Skeleton } from '@/components/ui/skeleton';

    let { component }: { component: Component } = $props();
    const rows = $derived(
        isBuiltin(component) && component.component === 'Textarea' ? (component.rows ?? 4) : undefined,
    );
    const height = $derived.by(() => {
        if (!isBuiltin(component)) return 'h-8';
        switch (component.component) {
            case 'RichEditor':
            case 'MarkdownEditor':
            case 'CodeEditor':
                return 'h-50';
            case 'FileUpload':
            case 'Repeater':
            case 'Builder':
            case 'KeyValue':
                return 'h-24';
            default:
                return 'h-8';
        }
    });
</script>

{#if rows}
    <Skeleton class="text-base md:text-sm" style={`height: calc(${rows}lh + 1rem + 2px)`} />
{:else}
    <Skeleton class={height} />
{/if}
