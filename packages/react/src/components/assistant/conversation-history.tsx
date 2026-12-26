import type { Conversation } from '@halogenhq/core';
import { CONVERSATION_TITLE_LIMIT, createConversationList } from '@halogenhq/core/assistant';
import { formatDate } from '@halogenhq/core/formatted-date';
import { announce } from '@ui-sdk/core';
import { EllipsisIcon, HistoryIcon } from 'lucide-react';
import { useEffect, useLayoutEffect, useRef, useState } from 'react';
import { ConfirmDialog } from '@/components/confirm-dialog';
import { Button } from '@/components/patterns/button';
import { EmptyState } from '@/components/patterns/empty-state';
import { NameTip } from '@/components/patterns/tip';
import { RenameDialog } from '@/components/rename-dialog';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuGroup,
    DropdownMenuItem,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
import { Skeleton } from '@/components/ui/skeleton';
import { useIsBelow } from '@/hooks/use-breakpoint';
import { useSnapshot } from '@/hooks/use-snapshot';
import { useFormattingLocale, useTimeZone } from '@/lib/format';
import { useTranslator } from '@/lib/i18n';
import { toast } from '@/lib/toast';

type Props = {
    conversationsUrl: string;
    // The ID of the one that shows.
    current?: string;
    onOpen: (id: string) => void;
    // The one that shows was deleted.
    onDeleted: () => void;
    focusComposer: () => void;
};

// The user's conversations, read anew each time that the button opens them.
export function ConversationHistory({ focusComposer, onOpen, ...list }: Props) {
    const t = useTranslator();
    const phone = useIsBelow('sm');
    const [open, setOpen] = useState(false);

    return (
        <Popover open={open} onOpenChange={setOpen} presentation={phone ? 'sheet' : 'popover'}>
            <NameTip
                name={t('assistant.history.title')}
                render={<PopoverTrigger render={<Button variant="ghost" size="icon-sm" />} />}
            >
                <HistoryIcon aria-hidden="true" />
            </NameTip>
            <PopoverContent
                align="end"
                aria-label={t('assistant.history.title')}
                className="responsive-dialog w-80 max-w-(--available-width) p-1.5"
            >
                <ConversationList
                    {...list}
                    onOpen={(id) => {
                        // A phone's keyboard would cover the conversation.
                        if (!phone) focusComposer();
                        setOpen(false);
                        if (id !== list.current) onOpen(id);
                    }}
                />
            </PopoverContent>
        </Popover>
    );
}

function ConversationList({ conversationsUrl, current, onOpen, onDeleted }: Omit<Props, 'focusComposer'>) {
    const t = useTranslator();
    const options = {
        conversationsUrl,
        t,
        onFailure: (title: string) => void toast({ status: 'danger', title }),
    };
    const [session] = useState(() => createConversationList(options));
    useLayoutEffect(() => session.setOptions(options));
    useEffect(() => void session.load(), [session]);
    const { conversations, loading, failed, hasMore } = useSnapshot(session, (snapshot) => snapshot);
    const [acting, setActing] = useState<Conversation | null>(null);
    const [dialog, setDialog] = useState<'rename' | 'delete' | null>(null);
    const ask = (conversation: Conversation, next: 'rename' | 'delete') => {
        setActing(conversation);
        setDialog(next);
    };

    // The focus goes to the first conversation that Show more brings, back to a row's menu after its dialog, and to a
    // neighbour after a delete.
    const root = useRef<HTMLDivElement>(null);
    const added = useRef<number | null>(null);
    const buttons = (index: number) => root.current?.querySelectorAll('[data-item]')[index]?.querySelectorAll('button');
    const afterDialog = (deleted: boolean) => {
        const index = conversations.findIndex(({ id }) => id === acting?.id);
        if (!deleted) return buttons(index)?.[1];
        return buttons(index + 1)?.[0] ?? buttons(index - 1)?.[0] ?? root.current;
    };
    useLayoutEffect(() => {
        if (added.current === null) return;
        buttons(added.current)?.[0].focus();
        added.current = null;
    }, [conversations]);

    const remove = async (id: string) => {
        if (!(await session.remove(id))) return;
        announce(t('assistant.history.deleted'));
        if (id === current) onDeleted();
    };

    const loadMore = async () => {
        added.current = conversations.length;
        await session.load();
        if (session.getSnapshot().failed) added.current = null;
    };

    return (
        <div ref={root} tabIndex={-1} className="flex flex-col gap-1 outline-none">
            {conversations.length > 0 && (
                <ul className="flex flex-col gap-0.5" aria-label={t('assistant.history.title')}>
                    {conversations.map((conversation) => (
                        <Row
                            key={conversation.id}
                            conversation={conversation}
                            isCurrent={conversation.id === current}
                            onOpen={() => onOpen(conversation.id)}
                            onRename={() => ask(conversation, 'rename')}
                            onDelete={() => ask(conversation, 'delete')}
                        />
                    ))}
                </ul>
            )}
            {loading && conversations.length === 0 && (
                <div role="status" aria-label={t('assistant.history.loading')} className="flex flex-col gap-3 p-2">
                    {[0, 1, 2].map((row) => (
                        <Skeleton key={row} aria-hidden="true" className="h-9 w-full" />
                    ))}
                </div>
            )}
            {!loading && !failed && !hasMore && conversations.length === 0 && (
                <EmptyState size="compact" titleAs="p" title={t('assistant.history.empty')} />
            )}
            {failed && (
                <p role="alert" className="px-2 py-1 text-destructive">
                    {t('assistant.history.failed')}
                </p>
            )}
            {(failed || (hasMore && conversations.length > 0)) && (
                <Button variant="ghost" size="sm" aria-busy={loading || undefined} onClick={() => void loadMore()}>
                    {t(failed ? 'assistant.try_again' : 'assistant.history.more')}
                </Button>
            )}
            {acting && dialog === 'rename' && (
                <RenameDialog
                    title={acting.title}
                    limit={CONVERSATION_TITLE_LIMIT}
                    onRename={(title) => session.rename(acting.id, title)}
                    onClose={() => setDialog(null)}
                    finalFocus={() => afterDialog(false)}
                />
            )}
            {acting && (
                <ConfirmDialog
                    open={dialog === 'delete'}
                    onClose={() => setDialog(null)}
                    title={t('screens.delete.heading', { title: acting.title })}
                    description={t('table.delete.description')}
                    submit={t('actions.delete')}
                    danger
                    onConfirm={() => void remove(acting.id)}
                    finalFocus={afterDialog}
                />
            )}
        </div>
    );
}

type RowProps = {
    conversation: Conversation;
    isCurrent: boolean;
    onOpen: () => void;
    onRename: () => void;
    onDelete: () => void;
};

function Row({ conversation: { title, status, lastMessageAt }, isCurrent, onOpen, onRename, onDelete }: RowProps) {
    const t = useTranslator();
    const used = formatDate(lastMessageAt, {
        format: 'since',
        locale: useFormattingLocale(),
        timeZone: useTimeZone(),
    });
    return (
        <li data-item="" className="flex items-center gap-0.5">
            <Button
                variant="ghost"
                aria-current={isCurrent || undefined}
                onClick={onOpen}
                className="h-auto min-w-0 flex-1 flex-col items-start gap-0 px-2 py-1.5 text-start font-normal whitespace-normal aria-[current=true]:bg-muted"
            >
                <span className="line-clamp-2 wrap-anywhere">{title}</span>
                {status ? (
                    <span className="text-xs text-muted-foreground">
                        {t(status === 'running' ? 'assistant.state.working' : 'assistant.state.waiting')}
                    </span>
                ) : (
                    used && (
                        <time dateTime={used.machine} title={used.full} className="text-xs text-muted-foreground">
                            {used.text}
                        </time>
                    )
                )}
            </Button>
            <DropdownMenu>
                <DropdownMenuTrigger
                    render={
                        <Button variant="ghost" size="icon-sm" aria-label={t('table.actions.open_for', { title })} />
                    }
                >
                    <EllipsisIcon aria-hidden="true" />
                </DropdownMenuTrigger>
                <DropdownMenuContent align="end" className="w-auto min-w-40">
                    <DropdownMenuGroup>
                        <DropdownMenuItem onClick={onRename}>{t('screens.rename')}</DropdownMenuItem>
                        <DropdownMenuItem variant="destructive" onClick={onDelete}>
                            {t('actions.delete')}
                        </DropdownMenuItem>
                    </DropdownMenuGroup>
                </DropdownMenuContent>
            </DropdownMenu>
        </li>
    );
}
