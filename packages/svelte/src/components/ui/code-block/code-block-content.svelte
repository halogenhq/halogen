<script lang="ts">
    import type { SvelteHTMLElements } from 'svelte/elements';
    import { cn } from '@/lib/cn';
    import CodeBlockLine from './code-block-line.svelte';

    let {
        class: className,
        children,
        code,
        style,
        wrap = false,
        lineNumbers = false,
        startLine = 1,
        ...props
    }: SvelteHTMLElements['pre'] & {
        // The text, which `lineNumbers` splits into lines: a snippet's can't be read.
        code?: string;
        wrap?: boolean;
        lineNumbers?: boolean;
        startLine?: number;
    } = $props();
</script>

<!-- A <pre> renders its white space, so its content is a snippet. -->
{#snippet content()}
    <code
        data-slot="code-block-code"
        class="grid min-h-lh min-w-max content-start in-data-numbered:grid-cols-[auto_1fr] in-data-wrap:min-w-0"
    >
        {#if code === undefined}
            {@render children?.()}
        {:else if lineNumbers}
            {#each code.replace(/\n$/, '').split('\n') as line, index (index)}
                <CodeBlockLine text={line} />
            {/each}
        {:else}
            {code}
        {/if}
    </code>
{/snippet}

<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
<pre
    data-slot="code-block-content"
    data-wrap={wrap || undefined}
    data-numbered={lineNumbers || undefined}
    dir="ltr"
    tabindex="0"
    style="counter-reset: line {startLine - 1};{style ?? ''}"
    class={cn(
        'min-h-0 min-w-0 scroll-fade-x scrollbar-thin overflow-auto px-3 py-3 text-start font-mono leading-relaxed outline-none group-has-data-[slot=code-block-footer]/code-block:pb-2 group-has-data-[slot=code-block-header]/code-block:pt-2 group-data-[size=sm]/code-block:px-2.5 group-data-[size=sm]/code-block:py-2.5 group-data-[size=sm]/code-block:group-has-data-[slot=code-block-header]/code-block:pt-1.5 data-wrap:scroll-fade-y data-wrap:wrap-break-word data-wrap:whitespace-pre-wrap',
        className,
    )}
    {...props}
    >{@render content()}</pre>
