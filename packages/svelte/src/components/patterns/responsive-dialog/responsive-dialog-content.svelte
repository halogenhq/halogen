<script lang="ts">
    import type { ComponentProps } from 'svelte';
    import DialogContent from '@/components/patterns/dialog.svelte';
    import { cn } from '@/lib/cn';

    let { class: className, ...props }: ComponentProps<typeof DialogContent> = $props();
</script>

<DialogContent class={cn('responsive-dialog', className)} {...props} />
