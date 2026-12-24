<script lang="ts">
    import type { SvelteHTMLElements } from 'svelte/elements';
    import { cn } from '@/lib/cn';

    let { class: className, children, ...props }: SvelteHTMLElements['fieldset'] = $props();
</script>

<fieldset
    data-slot="field-set"
    class={cn(
        'flex flex-col gap-4 has-[>[data-slot=checkbox-group]]:gap-3 has-[>[data-slot=radio-group]]:gap-3',
        className,
    )}
    {...props}
>
    {@render children?.()}
</fieldset>
