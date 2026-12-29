<script lang="ts">
    import { avatarClass, initials } from '@halogenhq/core';
    import { forValue, valueText } from '@halogenhq/core/table';
    import type { TextFormat } from '@halogenhq/core/value-look';
    import { Avatar, AvatarFallback } from '@/components/ui/avatar';
    import { cn } from '@/lib/cn';
    import TextValue from './text-value.svelte';

    let { format, item, last }: { format: TextFormat; item: unknown; last?: boolean } = $props();
    const name = $derived(forValue(format.labels, item)?.label ?? valueText(item));
</script>

{#if format.avatar}
    <span class="inline-flex max-w-full items-center gap-2 align-middle">
        <!-- Decorative: the name follows it. -->
        <Avatar size="sm" aria-hidden="true">
            <AvatarFallback class={cn('font-semibold group-data-[size=sm]/avatar:text-[0.625rem]', avatarClass(name))}>
                {initials(name)}
            </AvatarFallback>
        </Avatar>
        <span class="min-w-0 truncate"><TextValue {format} {item} {last} /></span>
    </span>
{:else}
    <TextValue {format} {item} {last} />
{/if}
