<script lang="ts">
    import type { SvelteHTMLElements } from 'svelte/elements';
    import { cn } from '@/lib/cn';

    let { class: className, children, ...props }: SvelteHTMLElements['div'] = $props();
</script>

<div
    data-slot="card-footer"
    class={cn('flex items-center rounded-b-xl border-t bg-muted/50 p-(--card-spacing)', className)}
    {...props}
>
    {@render children?.()}
</div>
