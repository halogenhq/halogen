<script lang="ts">
    import type { SvelteHTMLElements } from 'svelte/elements';
    import { cn } from '@/lib/cn';

    let {
        class: className,
        children,
        errors,
        ...props
    }: SvelteHTMLElements['div'] & { errors?: Array<{ message?: string } | undefined> } = $props();

    const unique = $derived([...new Map(errors?.map((error) => [error?.message, error])).values()]);
</script>

{#if children || unique.length > 1 || unique[0]?.message}
    <div role="alert" data-slot="field-error" class={cn('text-sm font-normal text-destructive', className)} {...props}>
        {#if children}
            {@render children()}
        {:else if unique.length === 1}
            {unique[0]?.message}
        {:else}
            <ul class="ms-4 flex list-disc flex-col gap-1">
                {#each unique as error (error)}
                    {#if error?.message}<li>{error.message}</li>{/if}
                {/each}
            </ul>
        {/if}
    </div>
{/if}
