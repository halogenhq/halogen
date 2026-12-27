<script lang="ts">
    import { isBlankText, trim, type DiscussionAssistant, type DiscussionUser } from '@halogenhq/core';
    import {
        assistantReads,
        mentionedKeys,
        mentionsAssistant,
        searchMentionUsers,
        withAssistant,
        withoutAssistant,
    } from '@halogenhq/core/discussions';
    import ArrowUpIcon from '@lucide/svelte/icons/arrow-up';
    import MessageSquareTextIcon from '@lucide/svelte/icons/message-square-text';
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
    import { useLocale } from '@/lib/panel-context.svelte';

    // No user has it as a key, whose text is a number or an identifier.
    const ASSISTANT = '@assistant';

    // `@` opens the menu of the users who may read the discussion, which the server searches, and Enter with Cmd or Ctrl
    // sends. The box keeps the focus once the message is sent. With an `assistant`, a mention of it asks it, and the lines
    // above the buttons say what it reads and who sees the answer before the message posts.
    let {
        url,
        send,
        label,
        placeholder,
        submitLabel,
        canCancel = false,
        autofocus = false,
        assistant,
        error,
        value = $bindable(),
        onCancel,
    }: {
        url: string;
        // Whether the server took the message.
        send: (
            body: string,
            mentions: Array<number | string>,
            picked: DiscussionUser[],
            asksAssistant: boolean,
        ) => Promise<boolean>;
        label: string;
        placeholder: string;
        submitLabel: string;
        canCancel?: boolean;
        autofocus?: boolean;
        assistant?: DiscussionAssistant & {
            // What one of the records is called.
            label: string;
            // Asks in the side panel, where the user alone reads the answer.
            onAskPrivately?: (question: string) => void;
        };
        // Why the server refused the message, whose text stays.
        error?: string;
        value: string;
        onCancel?: () => void;
    } = $props();

    const t = useTranslator();
    const locale = useLocale();
    const name = $derived(t('assistant.title'));
    const about = $props.id();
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
                const own =
                    assistant && name.toLowerCase().startsWith(query.toLowerCase())
                        ? [{ value: ASSISTANT, label: name }]
                        : [];
                const users = await searchMentionUsers(url, query, signal);
                for (const user of users) found.set(String(user.id), user);
                return [...own, ...users.map((user) => ({ value: String(user.id), label: user.name }))];
            },
        },
    ];
    function pick(key: string) {
        const user = found.get(key);
        if (user) picked = [...picked, user];
    }

    const asks = $derived(assistant !== undefined && mentionsAssistant(value, name, picked));
    const isBusy = $derived(asks && assistant?.isAnswering);
    function toggleAssistant() {
        value = asks ? withoutAssistant(value, name) : withAssistant(value, name);
        box?.focus();
    }

    async function submit() {
        const body = trim(value);
        if (!body || sending || isBusy) return;
        sending = true;
        try {
            if (await send(body, mentionedKeys(body, picked), picked, asks)) picked = [];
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

{#snippet assistantIcon()}<MessageSquareTextIcon class="size-4" aria-hidden="true" />{/snippet}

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
                aria-describedby={asks || error ? about : undefined}
                onkeydown={keyDown}
            />
            <MentionList
                label={t('discussions.mentions.label')}
                empty={t('discussions.mentions.empty')}
                apart={{ value: ASSISTANT, icon: assistantIcon }}
            />
        </TriggerMenu>
        <InputGroupAddon class="flex-wrap justify-end" align="block-end">
            {#if asks || error}
                <div id={about} class="flex w-full flex-col gap-1 text-xs font-normal text-muted-foreground">
                    {#if error}
                        <p class="text-destructive" role="alert">
                            {error}
                            {asks ? t('discussions.assistant.without', { name }) : ''}
                        </p>
                    {:else if isBusy}
                        <p>{t('discussions.assistant.busy')}</p>
                    {:else if assistant}
                        <p>{assistantReads(assistant, locale.current.language, t)}</p>
                        <p>{t('discussions.assistant.seen_by', { label: assistant.label })}</p>
                    {/if}
                </div>
            {/if}
            {#if assistant}
                <InputGroupButton
                    class="-ms-2 aria-pressed:bg-accent"
                    size="sm"
                    aria-pressed={asks}
                    onclick={toggleAssistant}
                >
                    {@render assistantIcon()}
                    {t('assistant.ask')}
                </InputGroupButton>
            {/if}
            {#if asks && assistant?.onAskPrivately}
                <InputGroupButton
                    size="sm"
                    onclick={() => assistant.onAskPrivately!(trim(withoutAssistant(value, name)))}
                >
                    {t('discussions.assistant.privately')}
                </InputGroupButton>
            {/if}
            <span class="flex-1"></span>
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
                disabled={sending || isBusy || isBlankText(value)}
                focusableWhenDisabled
            >
                <ArrowUpIcon aria-hidden="true" />
            </InputGroupButton>
        </InputGroupAddon>
    </InputGroup>
</form>
