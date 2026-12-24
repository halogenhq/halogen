<script module lang="ts">
    // A group counts the members past it.
    const SHOWN = 3;
</script>

<script lang="ts">
    import { avatarClass, initials, type PresenceMember } from '@halogenhq/core';
    import { Avatar, AvatarFallback, AvatarGroup, AvatarGroupCount, AvatarImage } from '@/components/ui/avatar';
    import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
    import { cn } from '@/lib/cn';

    // `label` names the group, and each member's tooltip their avatar.
    let {
        members,
        size = 'default',
        label,
        class: className,
    }: { members: PresenceMember[]; size?: 'default' | 'sm'; label: string; class?: string } = $props();
    const rest = $derived(members.length - SHOWN);
</script>

{#if members.length > 0}
    <AvatarGroup role="group" aria-label={label} class={className}>
        {#each members.slice(0, SHOWN) as member (String(member.id))}
            <Tooltip type="label">
                <TooltipTrigger>
                    <!-- An image, which the tooltip may name: a plain element may not take a name. -->
                    {#snippet render({ props })}
                        <Avatar {...props} {size} role="img">
                            {#if member.avatarUrl}<AvatarImage src={member.avatarUrl} alt="" />{/if}
                            <AvatarFallback aria-hidden="true" class={avatarClass(member.name)}>
                                {initials(member.name)}
                            </AvatarFallback>
                        </Avatar>
                    {/snippet}
                </TooltipTrigger>
                <TooltipContent>{member.name}</TooltipContent>
            </Tooltip>
        {/each}
        {#if rest > 0}<AvatarGroupCount class={cn(size === 'sm' && 'size-6 text-xs')}>+{rest}</AvatarGroupCount>{/if}
    </AvatarGroup>
{/if}
