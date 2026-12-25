<script lang="ts">
    import HistoryIcon from '@lucide/svelte/icons/history';
    import { Button } from '@/components/patterns/button';
    import { NameTip } from '@/components/patterns/tip';
    import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
    import { useTranslator } from '@/lib/i18n';
    import { useIsBelow } from '@/lib/use-breakpoint.svelte';
    import ConversationList from './conversation-list.svelte';

    // The user's conversations, read anew each time that the button opens them.
    let {
        conversationsUrl,
        current,
        focusComposer,
        onOpen,
        onDeleted,
    }: {
        conversationsUrl: string;
        // The ID of the one that shows.
        current?: string;
        focusComposer: () => void;
        onOpen: (id: string) => void;
        // The one that shows was deleted.
        onDeleted: () => void;
    } = $props();

    const t = useTranslator();
    const phone = useIsBelow(() => 'sm');
    let open = $state(false);

    function choose(id: string) {
        // A phone's keyboard would cover the conversation.
        if (!phone.current) focusComposer();
        open = false;
        if (id !== current) onOpen(id);
    }
</script>

<Popover bind:open presentation={phone.current ? 'sheet' : 'popover'}>
    <NameTip name={t('assistant.history.title')}>
        {#snippet render({ props })}
            <PopoverTrigger {...props}>
                {#snippet render({ props })}
                    <Button variant="ghost" size="icon-sm" {...props}><HistoryIcon aria-hidden="true" /></Button>
                {/snippet}
            </PopoverTrigger>
        {/snippet}
    </NameTip>
    <PopoverContent
        class="responsive-dialog w-80 max-w-(--available-width) p-1.5"
        align="end"
        aria-label={t('assistant.history.title')}
    >
        <ConversationList {conversationsUrl} {current} onOpen={choose} {onDeleted} />
    </PopoverContent>
</Popover>
