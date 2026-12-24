<script lang="ts">
    import { avatarClass, initials, type DiscussionUser } from '@halogenhq/core';
    import { Avatar, AvatarFallback, AvatarImage } from '@/components/ui/avatar';

    let { author }: { author?: DiscussionUser | null } = $props();
</script>

<Avatar class="size-8 shrink-0">
    {#if author?.avatarUrl}
        <AvatarImage src={author.avatarUrl} alt="" />
    {/if}
    <AvatarFallback class={author ? avatarClass(author.name) : undefined}>
        {author ? initials(author.name) : ''}
    </AvatarFallback>
</Avatar>
