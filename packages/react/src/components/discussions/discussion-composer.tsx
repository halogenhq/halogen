import { isBlankText, trim, type DiscussionAssistant, type DiscussionUser } from '@halogenhq/core';
import {
    assistantReads,
    mentionedKeys,
    mentionsAssistant,
    searchMentionUsers,
    withAssistant,
    withoutAssistant,
} from '@halogenhq/core/discussions';
import { matchesShortcut } from '@ui-sdk/core/shortcuts';
import {
    textFieldAdapter,
    TriggerMenu,
    type TextEditorAdapter,
    type TriggerDefinition,
} from '@ui-sdk/react/trigger-menu';
import { ArrowUpIcon, MessageSquareTextIcon } from 'lucide-react';
import { useId, useMemo, useRef, useState, type FormEvent, type KeyboardEvent } from 'react';
import { MentionList } from '@/components/patterns/mention-list';
import { InputGroup, InputGroupAddon, InputGroupButton, InputGroupTextarea } from '@/components/ui/input-group';
import { useTranslator } from '@/lib/i18n';
import { useLocale } from '@/lib/panel-context';

// No user has it as a key, whose text is a number or an identifier.
const ASSISTANT = '@assistant';

// `@` opens the menu of the users who may read the discussion, which the server searches, and Enter with Cmd or Ctrl
// sends. The box keeps the focus once the message is sent. With an `assistant`, a mention of it asks it, and the lines
// above the buttons say what it reads and who sees the answer before the message posts.
export function DiscussionComposer({
    url,
    value,
    onChange,
    onSubmit,
    label,
    placeholder,
    submitLabel,
    onCancel,
    autoFocus,
    assistant,
    error,
}: {
    url: string;
    value: string;
    onChange: (value: string) => void;
    onSubmit: (
        body: string,
        mentions: Array<number | string>,
        picked: DiscussionUser[],
        asksAssistant: boolean,
    ) => Promise<boolean>;
    label: string;
    placeholder: string;
    submitLabel: string;
    onCancel?: () => void;
    autoFocus?: boolean;
    assistant?: DiscussionAssistant & {
        // What one of the records is called.
        label: string;
        // Asks in the side panel, where the user alone reads the answer.
        onAskPrivately?: (question: string) => void;
    };
    // Why the server refused the message, whose text stays.
    error?: string;
}) {
    const t = useTranslator();
    const { language } = useLocale();
    const name = t('assistant.title');
    const about = useId();
    const box = useRef<HTMLTextAreaElement>(null);
    const [editor, setEditor] = useState<TextEditorAdapter>();
    const [picked, setPicked] = useState<DiscussionUser[]>([]);
    const [sending, setSending] = useState(false);
    // The users of the last search, by key, which a chosen item's value names.
    const found = useRef(new Map<string, DiscussionUser>());

    const canAsk = assistant !== undefined;
    const triggers = useMemo<TriggerDefinition[]>(
        () => [
            {
                char: '@',
                items: async (query, { signal }) => {
                    const own =
                        canAsk && name.toLowerCase().startsWith(query.toLowerCase())
                            ? [{ value: ASSISTANT, label: name }]
                            : [];
                    const users = await searchMentionUsers(url, query, signal);
                    for (const user of users) found.current.set(String(user.id), user);
                    return [...own, ...users.map((user) => ({ value: String(user.id), label: user.name }))];
                },
            },
        ],
        [url, canAsk, name],
    );
    const asks = canAsk && mentionsAssistant(value, name, picked);
    const isBusy = asks && assistant?.isAnswering;

    async function submit(event?: FormEvent) {
        event?.preventDefault();
        const body = trim(value);
        if (!body || sending || isBusy) return;
        setSending(true);
        try {
            if (await onSubmit(body, mentionedKeys(body, picked), picked, asks)) setPicked([]);
        } finally {
            setSending(false);
            box.current?.focus();
        }
    }

    function keyDown(event: KeyboardEvent<HTMLTextAreaElement>) {
        // The menu takes Enter while it's open.
        if (!event.defaultPrevented && matchesShortcut(event.nativeEvent, 'mod+enter')) {
            event.preventDefault();
            void submit();
        }
    }

    return (
        <form onSubmit={submit}>
            <InputGroup>
                <TriggerMenu
                    editor={editor}
                    triggers={triggers}
                    onSelect={(value) => {
                        const user = found.current.get(value);
                        if (user) setPicked((users) => [...users, user]);
                    }}
                >
                    <InputGroupTextarea
                        ref={(element) => {
                            box.current = element;
                            if (element && editor?.element !== element) setEditor(textFieldAdapter(element));
                        }}
                        value={value}
                        aria-label={label}
                        placeholder={placeholder}
                        autoFocus={autoFocus}
                        rows={2}
                        className="max-h-48 min-h-12"
                        aria-describedby={asks || error ? about : undefined}
                        onChange={(event) => onChange(event.target.value)}
                        onKeyDown={keyDown}
                    />
                    <MentionList
                        label={t('discussions.mentions.label')}
                        empty={t('discussions.mentions.empty')}
                        apart={{
                            value: ASSISTANT,
                            icon: <MessageSquareTextIcon aria-hidden="true" className="size-4" />,
                        }}
                    />
                </TriggerMenu>
                <InputGroupAddon align="block-end" className="flex-wrap justify-end">
                    {(asks || error) && (
                        <div
                            id={about}
                            className="flex w-full flex-col gap-1 text-xs font-normal text-muted-foreground"
                        >
                            {error ? (
                                <p role="alert" className="text-destructive">
                                    {error} {asks && t('discussions.assistant.without', { name })}
                                </p>
                            ) : isBusy ? (
                                <p>{t('discussions.assistant.busy')}</p>
                            ) : (
                                <>
                                    <p>{assistantReads(assistant!, language, t)}</p>
                                    <p>{t('discussions.assistant.seen_by', { label: assistant!.label })}</p>
                                </>
                            )}
                        </div>
                    )}
                    {canAsk && (
                        <InputGroupButton
                            size="sm"
                            className="-ms-2 aria-pressed:bg-accent"
                            aria-pressed={asks}
                            onClick={() => {
                                onChange(asks ? withoutAssistant(value, name) : withAssistant(value, name));
                                box.current?.focus();
                            }}
                        >
                            <MessageSquareTextIcon aria-hidden="true" />
                            {t('assistant.ask')}
                        </InputGroupButton>
                    )}
                    {asks && assistant?.onAskPrivately && (
                        <InputGroupButton
                            size="sm"
                            onClick={() => assistant.onAskPrivately!(trim(withoutAssistant(value, name)))}
                        >
                            {t('discussions.assistant.privately')}
                        </InputGroupButton>
                    )}
                    <span className="flex-1" />
                    {onCancel && (
                        <InputGroupButton size="sm" onClick={onCancel}>
                            {t('discussions.composer.cancel')}
                        </InputGroupButton>
                    )}
                    <InputGroupButton
                        type="submit"
                        variant="default"
                        size="icon-sm"
                        // The registry fades the whole group around a button that is disabled by its native attribute.
                        className="data-disabled:opacity-50"
                        aria-label={submitLabel}
                        disabled={sending || isBusy || isBlankText(value)}
                        focusableWhenDisabled
                    >
                        <ArrowUpIcon aria-hidden="true" />
                    </InputGroupButton>
                </InputGroupAddon>
            </InputGroup>
        </form>
    );
}
