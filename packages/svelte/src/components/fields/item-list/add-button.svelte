<script lang="ts">
    import PlusIcon from '@lucide/svelte/icons/plus';
    import type { Snippet } from 'svelte';
    import { Button, type ButtonProps } from '@/components/patterns/button';

    let { children: label, ...props }: ButtonProps & { children: Snippet } = $props();
</script>

<Button {...props} type="button" variant="outline" size="sm" class="w-fit" data-item-add="">
    <PlusIcon aria-hidden="true" data-icon="inline-start" />
    {@render label()}
</Button>
