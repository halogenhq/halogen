<script lang="ts">
    import type { SvelteHTMLElements } from 'svelte/elements';
    import { Textarea } from '@/components/ui/textarea';
    import { cn } from '@/lib/cn';

    let { class: className, value = $bindable(), ...props }: SvelteHTMLElements['textarea'] = $props();
</script>

<Textarea
    data-slot="input-group-control"
    class={cn(
        'flex-1 resize-none rounded-none border-0 bg-transparent py-2 shadow-none ring-0 focus-visible:ring-0 disabled:bg-transparent disabled:opacity-100 aria-invalid:ring-0 dark:bg-transparent dark:disabled:bg-transparent',
        className,
    )}
    bind:value
    {...props}
/>
