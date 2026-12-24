<script lang="ts">
    import { AvatarImage as AvatarImagePrimitive } from '@ui-sdk/svelte/avatar';
    import type { ComponentProps } from 'svelte';
    import { cn } from '@/lib/cn';

    let { class: className, ...props }: ComponentProps<typeof AvatarImagePrimitive> = $props();
</script>

<AvatarImagePrimitive class={cn('aspect-square size-full rounded-full object-cover', className)} {...props} />
