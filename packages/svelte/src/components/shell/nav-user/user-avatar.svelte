<script lang="ts">
    import { avatarClass, initials, type PanelUser } from '@halogenhq/core';
    import { Avatar, AvatarFallback, AvatarImage } from '@/components/ui/avatar';

    let { user }: { user: PanelUser } = $props();
</script>

<Avatar aria-hidden="true">
    {#if user.avatarUrl}<AvatarImage src={user.avatarUrl} alt="" />{/if}
    <!-- Decorative, as the image is: the user's name follows it. -->
    <AvatarFallback aria-hidden="true" class={avatarClass(user.name)}>{initials(user.name)}</AvatarFallback>
</Avatar>
