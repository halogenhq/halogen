<script lang="ts">
    import type { ComponentProps } from 'svelte';
    import { PopoverContent } from '@/components/ui/popover';

    let props: ComponentProps<typeof PopoverContent> = $props();
</script>

<PopoverContent side="top" initialFocus="none" class="w-auto max-w-xs px-2 py-1 text-xs" {...props} />
