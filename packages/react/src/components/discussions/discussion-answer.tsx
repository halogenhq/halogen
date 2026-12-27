import type { DiscussionAnswer as Answer, DiscussionMessage as Message } from '@halogenhq/core';
import { answerReads } from '@halogenhq/core/discussions';
import { MessageSquareTextIcon } from 'lucide-react';
import { useState } from 'react';
import { ConfirmDelete, DeletedMessage, MessageActions, MessageLayout } from '@/components/discussions/message-layout';
import { Button } from '@/components/patterns/button';
import { Spinner } from '@/components/patterns/spinner';
import { Suspense } from '@/components/suspense';
import { useTranslator } from '@/lib/i18n';
import { lazyExport } from '@/lib/lazy';
import { useLocale } from '@/lib/panel-context';

const AnswerText = lazyExport(() => import('@/components/entries/rich-text'), 'AnswerText');

// An answer of the assistant's, with who asked for it and what it was made of. Whoever asked and the moderators stop one
// that runs. One that failed is its asker's alone, who tries again or removes it.
export function DiscussionAnswer({
    message,
    answer,
    onDelete,
    onAskAgain,
}: {
    message: Message;
    answer: Answer;
    onDelete?: () => void;
    onAskAgain?: () => void;
}) {
    const t = useTranslator();
    const { language } = useLocale();
    const [confirming, setConfirming] = useState(false);
    const name = message.author?.name ?? t('discussions.former_user');
    const askedBy = message.isOwn
        ? t('discussions.assistant.asked_by_you')
        : t('discussions.assistant.asked_by', { name });
    const canDelete = onDelete && message.canDelete;
    return (
        <MessageLayout
            label={`${t('assistant.title')}, ${askedBy}`}
            avatar={
                <span className="flex size-8 shrink-0 items-center justify-center rounded-full border text-muted-foreground">
                    <MessageSquareTextIcon aria-hidden="true" className="size-4" />
                </span>
            }
            message={message}
            heading={
                <>
                    <span className="font-semibold">{t('assistant.title')}</span>
                    <span className="text-muted-foreground">, {askedBy}</span>
                </>
            }
        >
            {message.deleted ? (
                <DeletedMessage />
            ) : answer.status === 'running' ? (
                <>
                    <p className="flex items-center gap-2 text-sm text-muted-foreground">
                        <Spinner />
                        {message.isOwn
                            ? t('discussions.assistant.answering_you')
                            : t('discussions.assistant.answering', { name })}
                    </p>
                    {canDelete && (
                        <MessageActions>
                            <Button variant="ghost" size="xs" onClick={onDelete}>
                                {t('assistant.stop')}
                            </Button>
                        </MessageActions>
                    )}
                </>
            ) : answer.status === 'failed' ? (
                <>
                    <p className="text-sm">{t('discussions.assistant.failed')}</p>
                    <MessageActions>
                        {onAskAgain && (
                            <Button variant="ghost" size="xs" onClick={onAskAgain}>
                                {t('assistant.try_again')}
                            </Button>
                        )}
                        {canDelete && (
                            <Button variant="ghost" size="xs" onClick={onDelete}>
                                {t('discussions.assistant.remove')}
                            </Button>
                        )}
                    </MessageActions>
                </>
            ) : (
                <>
                    <div className="text-sm wrap-anywhere">
                        <Suspense fallback={<p className="whitespace-pre-wrap">{message.body}</p>}>
                            <AnswerText source={message.body ?? ''} />
                        </Suspense>
                    </div>
                    {answer.read && (
                        <p className="mt-1 text-xs text-muted-foreground">{answerReads(answer.read, language, t)}</p>
                    )}
                    {canDelete && (
                        <MessageActions>
                            {confirming ? (
                                <ConfirmDelete
                                    id={message.id}
                                    onDelete={onDelete}
                                    onCancel={() => setConfirming(false)}
                                />
                            ) : (
                                <Button
                                    variant="ghost"
                                    size="xs"
                                    data-message-action="delete"
                                    onClick={() => setConfirming(true)}
                                >
                                    {t('discussions.delete')}
                                </Button>
                            )}
                        </MessageActions>
                    )}
                </>
            )}
        </MessageLayout>
    );
}
