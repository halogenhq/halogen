<script lang="ts">
    import { initials } from '@halogenhq/core';
    import { Avatar, AvatarFallback, AvatarImage } from '@/components/ui/avatar';
    import { cn } from '@/lib/cn';

    let { name, avatarUrl, class: className }: { name: string; avatarUrl?: string; class: string } = $props();
</script>

<Avatar aria-hidden="true" class={cn('rounded-lg after:rounded-lg', className)}>
    {#if avatarUrl}<AvatarImage src={avatarUrl} alt="" class="rounded-lg" />{/if}
    <!-- Decorative, as the image is: the tenant's name follows it. -->
    <AvatarFallback aria-hidden="true" class="rounded-lg">{initials(name)}</AvatarFallback>
</Avatar>
