<script lang="ts">
    import MoreHorizontalIcon from '@lucide/svelte/icons/more-horizontal';
    import type { Snippet } from 'svelte';
    import { Button } from '@/components/patterns/button';
    import { DropdownMenu, DropdownMenuContent, DropdownMenuTrigger } from '@/components/ui/dropdown-menu';
    import { useTranslator } from '@/lib/i18n';
    import { useIsBelow } from '@/lib/use-breakpoint.svelte';

    // A row's own menu while the rows move, whose items do what a drag does for who can't drag.
    let { title, children }: { title: string; children: Snippet } = $props();
    const t = useTranslator();
    const phone = useIsBelow(() => 'sm');
</script>

<div class="flex justify-end">
    <DropdownMenu presentation={phone.current ? 'sheet' : 'popover'}>
        <DropdownMenuTrigger>
            {#snippet render({ props })}
                <Button variant="ghost" size="icon-sm" {...props} aria-label={t('table.actions.open_for', { title })}>
                    <MoreHorizontalIcon aria-hidden="true" />
                </Button>
            {/snippet}
        </DropdownMenuTrigger>
        <DropdownMenuContent align="end" class="responsive-dialog data-[presentation=popover]:w-max!">
            {@render children()}
        </DropdownMenuContent>
    </DropdownMenu>
</div>
