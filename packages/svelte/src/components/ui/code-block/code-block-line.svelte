<script module lang="ts">
    import { cva, type VariantProps } from 'class-variance-authority';

    export const codeBlockLineVariants = cva(
        "relative -mx-3 block min-h-lh px-3 group-data-[size=sm]/code-block:-mx-2.5 group-data-[size=sm]/code-block:px-2.5 before:min-w-6 before:text-end before:text-muted-foreground after:absolute after:start-1 after:top-0 after:text-muted-foreground after:select-none in-data-numbered:col-span-2 in-data-numbered:grid in-data-numbered:grid-cols-subgrid in-data-numbered:gap-x-3 in-data-numbered:[counter-increment:line] in-data-numbered:before:content-[counter(line)] in-data-numbered:before:select-none in-data-numbered:supports-[content:counter(line)_/_'']:before:content-[counter(line)_/_'']",
        {
            variants: {
                variant: {
                    default: '',
                    added: "bg-muted after:content-['+']",
                    removed: "bg-destructive/10 after:text-destructive after:content-['−']",
                    highlighted: 'bg-muted',
                },
            },
            defaultVariants: {
                variant: 'default',
            },
        },
    );

    export type CodeBlockLineVariants = VariantProps<typeof codeBlockLineVariants>;
</script>

<script lang="ts">
    import type { SvelteHTMLElements } from 'svelte/elements';
    import { cn } from '@/lib/cn';

    let {
        class: className,
        variant = 'default',
        text,
        children,
        ...props
    }: SvelteHTMLElements['span'] & CodeBlockLineVariants & { text?: string } = $props();
</script>

<!-- An empty line holds a newline so copying a selection keeps blank lines. -->
{#snippet content()}{#if children}{@render children()}{:else}{text || '\n'}{/if}{/snippet}

<span
    data-slot="code-block-line"
    data-variant={variant}
    class={cn(codeBlockLineVariants({ variant }), className)}
    {...props}
>
    <span data-slot="code-block-line-content" class="min-w-0">{@render content()}</span>
</span>
