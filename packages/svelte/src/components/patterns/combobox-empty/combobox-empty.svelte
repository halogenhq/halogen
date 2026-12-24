<script lang="ts">
    import type { ComponentProps } from 'svelte';
    import { ComboboxEmpty as RegistryEmpty } from '@/components/ui/combobox';
    import { cn } from '@/lib/cn';

    let { class: className, ...props }: ComponentProps<typeof RegistryEmpty> = $props();
</script>

<RegistryEmpty class={cn('px-2 pt-3 pb-1', className)} {...props} />
