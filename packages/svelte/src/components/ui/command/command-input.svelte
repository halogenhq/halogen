<script lang="ts">
    import SearchIcon from '@lucide/svelte/icons/search';
    import { CommandInput as CommandInputPrimitive } from '@ui-sdk/svelte/command';
    import type { ComponentProps } from 'svelte';
    import { InputGroup, InputGroupAddon } from '@/components/ui/input-group';
    import { cn } from '@/lib/cn';

    let { class: className, ...props }: ComponentProps<typeof CommandInputPrimitive> = $props();
</script>

<div data-slot="command-input-wrapper" class="p-1 pb-0">
    <InputGroup class="h-8! rounded-lg! border-input/30 bg-input/30 shadow-none! *:data-[slot=input-group-addon]:ps-2!">
        <CommandInputPrimitive
            aria-label={props.placeholder || 'Search'}
            class={cn('w-full text-sm outline-hidden disabled:cursor-not-allowed disabled:opacity-50', className)}
            {...props}
        />
        <InputGroupAddon>
            <SearchIcon class="size-4 shrink-0 opacity-50" />
        </InputGroupAddon>
    </InputGroup>
</div>
