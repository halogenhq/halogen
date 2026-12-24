<script lang="ts">
    import { isBlankText, trim, type DiscussionUser } from '@halogenhq/core';
    import { mentionedKeys, searchMentionUsers } from '@halogenhq/core/discussions';
    import ArrowUpIcon from '@lucide/svelte/icons/arrow-up';
    import { matchesShortcut } from '@ui-sdk/core/shortcuts';
    import {
        textFieldAdapter,
        TriggerMenu,
        type TextEditorAdapter,
        type TriggerDefinition,
    } from '@ui-sdk/svelte/trigger-menu';
    import { untrack } from 'svelte';
    import MentionList from '@/components/patterns/mention-list.svelte';
    import { InputGroup, InputGroupAddon, InputGroupButton, InputGroupTextarea } from '@/components/ui/input-group';
    import { useTranslator } from '@/lib/i18n';

    // `@` opens the menu of the users who may read the discussion, which the server searches, and Enter with Cmd or Ctrl
    // sends. The box keeps the focus once the message is sent.
    let {
        url,
        send,
        label,
        placeholder,
        submitLabel,
        canCancel = false,
        autofocus = false,
        value = $bindable(),
        onCancel,
    }: {
        url: string;
        // Whether the server took the message.
        send: (body: string, mentions: Array<number | string>, picked: DiscussionUser[]) => Promise<boolean>;
        label: string;
        placeholder: string;
        submitLabel: string;
        canCancel?: boolean;
        autofocus?: boolean;
        value: string;
        onCancel?: () => void;
    } = $props();

    const t = useTranslator();
    let box: HTMLElement | null = null;
    let editor = $state.raw<TextEditorAdapter>();
    let picked = $state.raw<DiscussionUser[]>([]);
    let sending = $state(false);
    // The users of the last search, by key, which a chosen item's value names.
    const found = new Map<string, DiscussionUser>();

    function hold(element: HTMLElement) {
        box = element;
        editor = textFieldAdapter(element as HTMLTextAreaElement);
        if (untrack(() => autofocus)) element.focus();
        return () => (box = null);
    }

    const triggers: TriggerDefinition[] = [
        {
            char: '@',
            items: async (query, { signal }) => {
                const users = await searchMentionUsers(url, query, signal);
                for (const user of users) found.set(String(user.id), user);
                return users.map((user) => ({ value: String(user.id), label: user.name }));
            },
        },
    ];
    function pick(key: string) {
        const user = found.get(key);
        if (user) picked = [...picked, user];
    }

    async function submit() {
        const body = trim(value);
        if (!body || sending) return;
        sending = true;
        try {
            if (await send(body, mentionedKeys(body, picked), picked)) picked = [];
        } finally {
            sending = false;
            box?.focus();
        }
    }

    function keyDown(event: KeyboardEvent) {
        // The menu takes Enter while it's open.
        if (!event.defaultPrevented && matchesShortcut(event, 'mod+enter')) {
            event.preventDefault();
            void submit();
        }
    }
</script>

<form
    onsubmit={(event) => {
        event.preventDefault();
        void submit();
    }}
>
    <InputGroup>
        <TriggerMenu {editor} {triggers} onSelect={pick}>
            <InputGroupTextarea
                class="max-h-48 min-h-12"
                {@attach hold}
                bind:value
                aria-label={label}
                {placeholder}
                rows={2}
                onkeydown={keyDown}
            />
            <MentionList label={t('discussions.mentions.label')} empty={t('discussions.mentions.empty')} />
        </TriggerMenu>
        <InputGroupAddon class="justify-end" align="block-end">
            {#if canCancel}
                <InputGroupButton size="sm" onclick={onCancel}>
                    {t('discussions.composer.cancel')}
                </InputGroupButton>
            {/if}
            <!-- The registry fades the whole group around a button that is disabled by its native attribute. -->
            <InputGroupButton
                class="data-disabled:opacity-50"
                type="submit"
                variant="default"
                size="icon-sm"
                aria-label={submitLabel}
                disabled={sending || isBlankText(value)}
                focusableWhenDisabled
            >
                <ArrowUpIcon aria-hidden="true" />
            </InputGroupButton>
        </InputGroupAddon>
    </InputGroup>
</form>
