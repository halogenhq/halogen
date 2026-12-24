<script lang="ts">
    import XIcon from '@lucide/svelte/icons/x';
    import type { ComponentProps } from 'svelte';
    import { InputGroupButton } from '@/components/ui/input-group';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';

    // A plain select and a tree have button triggers, so the clear must be a sibling of the trigger.
    let { class: className, ...props }: ComponentProps<typeof InputGroupButton> & { class?: string } = $props();
    const t = useTranslator();
</script>

<InputGroupButton
    size="icon-xs"
    aria-label={t('actions.clear')}
    class={cn('absolute end-9 top-1/2 -translate-y-1/2 text-muted-foreground', className)}
    {...props}
>
    <XIcon aria-hidden="true" />
</InputGroupButton>
