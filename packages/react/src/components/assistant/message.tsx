import {
    UNDO_ACTION,
    type ApprovalsWrite,
    type ConversationMessage,
    type ConversationPart,
    type ToolApproval,
    type ToolMessagePart,
} from '@halogenhq/core';
import { argumentRows, toolCall } from '@halogenhq/core/assistant';
import { renderAnswer } from '@halogenhq/core/markdown';
import { Link } from '@inertiajs/react';
import {
    CheckIcon,
    ChevronRightIcon,
    CircleSlashIcon,
    LoaderCircleIcon,
    UserRoundCheckIcon,
    UserRoundXIcon,
    XIcon,
} from 'lucide-react';
import { useId, useMemo, useState } from 'react';
import { namesItsRecord, ProposalCard, ProposalRecords } from '@/components/assistant/proposal-card';
import { NotificationActions } from '@/components/notification-actions';
import { Suspense } from '@/components/suspense';
import { Collapsible, CollapsibleContent, CollapsibleTrigger } from '@/components/ui/collapsible';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { lazyExport } from '@/lib/lazy';
import { usePanel } from '@/lib/panel-context';

// A screen's parts bring the table's, the chart's and the record's code, which only a screen loads.
const ScreenOutput = lazyExport(() => import('@/components/screens/screen-output'), 'ScreenOutput');

type Props = {
    message: ConversationMessage;
    // Whether its stream is being read, so that its text still grows.
    reading?: boolean;
    conversation: string | undefined;
    conversationsUrl: string;
    onAnswer: (answers: ApprovalsWrite['answers']) => void;
};

// A message under a heading of its own: the user's text as typed, or the assistant's text as Markdown, a line for each
// call, and one card for the proposals that wait.
export function Message({ message, reading = false, conversation, conversationsUrl, onAnswer }: Props) {
    const t = useTranslator();
    const mine = message.role === 'user';
    const waiting = message.parts.filter(
        (part): part is ToolMessagePart => part.type === 'dynamic-tool' && part.state === 'approval-requested',
    );
    // A provider may end a step with no text and no call, as on a refusal that it drops, which would otherwise show nothing.
    const isEmpty =
        !mine &&
        message.metadata.status === 'completed' &&
        !message.parts.some(
            (part) => part.type === 'dynamic-tool' || (part.type === 'text' && part.text.trim() !== ''),
        );
    return (
        <article className="flex flex-col gap-2">
            <h3 className="sr-only">{t(mine ? 'assistant.you' : 'assistant.title')}</h3>
            {message.parts.map((part, index) => (
                <Part
                    key={index}
                    part={part}
                    afterStep={
                        message.parts
                            .slice(0, index)
                            .filter((each) => each.type !== 'step-start')
                            .at(-1)?.type === 'dynamic-tool'
                    }
                    mine={mine}
                    reading={reading}
                    conversation={conversation}
                    conversationsUrl={conversationsUrl}
                />
            ))}
            {waiting.length > 0 && <ProposalCard calls={waiting} onAnswer={onAnswer} />}
            {isEmpty && <p className="text-muted-foreground">{t('assistant.no_answer')}</p>}
        </article>
    );
}

function Part({
    part,
    afterStep,
    mine,
    reading,
    conversation,
    conversationsUrl,
}: {
    part: ConversationPart;
    afterStep: boolean;
    mine: boolean;
    reading: boolean;
    conversation: string | undefined;
    conversationsUrl: string;
}) {
    switch (part.type) {
        case 'text':
            if (mine) return <p className="self-end rounded-lg bg-muted px-3 py-2 whitespace-pre-wrap">{part.text}</p>;
            // Drawing Markdown reads the whole text, so drawing it as each word comes costs more the longer the answer
            // grows, and a long one holds the page. The text shows as it comes, and as Markdown once it ends.
            // The text after the steps starts a block of its own, apart from their lines, whatever its first element.
            if (reading && part.state === 'streaming')
                return <p className={cn('whitespace-pre-wrap', afterStep && 'mt-2')}>{part.text}</p>;
            return <Answer text={part.text} className={cn(afterStep && 'mt-2')} />;
        case 'dynamic-tool':
            if (part.state === 'approval-requested') return null;
            return (
                <>
                    {part.approval?.approved !== undefined && <Answered approval={part.approval} />}
                    <Step part={part} conversation={conversation} conversationsUrl={conversationsUrl} />
                    {part.output && 'screen' in part.output && conversation && (
                        <Suspense>
                            <ScreenOutput
                                view={part.output.screen}
                                conversation={conversation}
                                toolCall={part.toolCallId}
                            />
                        </Suspense>
                    )}
                </>
            );
        default:
            return null;
    }
}

// The model writes Markdown, which core draws without images, HTML or links out of the panel.
function Answer({ text, className }: { text: string; className?: string }) {
    const { path } = usePanel();
    const html = useMemo(() => renderAnswer(text, path), [text, path]);
    return <div className={cn('rich-content', className)} dangerouslySetInnerHTML={{ __html: html }} />;
}

// The user's answer to a proposal, which stays as one line once its card goes, and opens to the records that it named.
function Answered({ approval }: { approval: ToolApproval }) {
    const t = useTranslator();
    const proposal = approval.descriptor;
    if (!proposal) return null;
    const Icon = approval.approved ? UserRoundCheckIcon : UserRoundXIcon;
    // Its icon keeps its text in line with the steps' around it.
    const line = (
        <>
            <Icon aria-hidden="true" className="size-4 shrink-0" />
            <span className="min-w-0 flex-1">
                {t(approval.approved ? 'assistant.proposal.approved' : 'assistant.proposal.declined', {
                    proposal: proposal.summary,
                })}
            </span>
        </>
    );
    const opens = proposal.records.length > 0 && (!namesItsRecord(proposal) || !!proposal.records[0].description);
    if (!opens) return <p className="flex items-center gap-2 text-muted-foreground">{line}</p>;
    return (
        <Collapsible>
            <CollapsibleTrigger className="group/step flex w-full items-center gap-2 text-start text-muted-foreground">
                {line}
                <Chevron />
            </CollapsibleTrigger>
            <CollapsibleContent className="mt-2 ps-6 text-xs">
                <ProposalRecords proposal={proposal} />
            </CollapsibleContent>
        </Collapsible>
    );
}

function Chevron() {
    return (
        <ChevronRightIcon
            aria-hidden="true"
            className="size-4 shrink-0 transition-transform rtl:rotate-180 group-data-open/step:rotate-90 rtl:group-data-open/step:rotate-90"
        />
    );
}

const ICONS = {
    'input-available': LoaderCircleIcon,
    'approval-requested': LoaderCircleIcon,
    'approval-responded': LoaderCircleIcon,
    'output-available': CheckIcon,
    'output-error': XIcon,
    'output-denied': CircleSlashIcon,
};

// One line on what a call did, with the Undo of an action that offers one, which opens to the records that it read or
// wrote, its arguments as rows, then as JSON, and what the AI provider received.
function Step({
    part,
    conversation,
    conversationsUrl,
}: {
    part: ToolMessagePart;
    conversation: string | undefined;
    conversationsUrl: string;
}) {
    const t = useTranslator();
    const { path } = usePanel();
    const [sent, setSent] = useState<string | null>(null);
    const [undone, setUndone] = useState(false);
    const Icon = ICONS[part.state];
    const output = part.output;
    const summary = output && 'summary' in output ? output : undefined;
    const actions = summary?.notification?.actions ?? [];
    // A done step says what it did, as "Read 8 posts", and a screen's own title heads its card below.
    const line =
        (output && 'summary' in output && output.summary) ||
        (output && 'screen' in output && t('assistant.did.showed')) ||
        part.title ||
        part.toolName;
    const working = part.state === 'input-available' || part.state === 'approval-responded';
    const rows = argumentRows(part.input);
    const error = useId();
    return (
        <Collapsible
            onOpenChange={(open) => {
                if (!open || sent !== null || !conversation) return;
                toolCall(conversationsUrl, conversation, part.toolCallId).then(
                    (call) => setSent(JSON.stringify(call.result, null, 2)),
                    () => setSent(''),
                );
            }}
        >
            <CollapsibleTrigger
                className="group/step flex w-full items-center gap-2 text-start text-muted-foreground"
                aria-describedby={part.state === 'output-error' ? error : undefined}
            >
                <Icon aria-hidden="true" className={cn('size-4 shrink-0', working && 'motion-safe:animate-spin')} />
                <span className="min-w-0 flex-1">{line}</span>
                <Chevron />
            </CollapsibleTrigger>
            {/* The error describes the line rather than running on in its name. */}
            {part.state === 'output-error' && (
                <span id={error} className="sr-only">
                    {part.errorText}
                </span>
            )}
            {actions.length > 0 && !undone && (
                <div className="flex flex-wrap items-center gap-3 ps-6">
                    <NotificationActions
                        actions={actions}
                        panelPath={path}
                        onAction={(action, _event, run) => {
                            if (action.name === UNDO_ACTION) setUndone(true);
                            run?.();
                        }}
                    />
                </div>
            )}
            <CollapsibleContent className="mt-2 flex flex-col gap-2 ps-6 text-xs">
                {part.errorText && <p>{part.errorText}</p>}
                {summary?.records && summary.records.length > 0 && (
                    // Each line is a target's height, 44 px on a coarse pointer, since the links stack.
                    <ul className="flex flex-col">
                        {summary.records.map((record, index) => (
                            <li key={index} className="flex min-h-(--hit) items-center">
                                {record.url ? (
                                    <Link
                                        className="flex min-h-(--hit) flex-1 items-center text-primary-text link-underline"
                                        href={record.url}
                                    >
                                        {record.title}
                                    </Link>
                                ) : (
                                    record.title
                                )}
                            </li>
                        ))}
                    </ul>
                )}
                {output && 'suggestions' in output && (
                    <p>{t('assistant.suggested', { count: output.suggestions.length })}</p>
                )}
                {rows.length > 0 && (
                    <dl className="flex flex-col gap-1">
                        {rows.map((row) => (
                            <div key={row.name} className="flex gap-3">
                                <dt className="max-w-1/2 shrink-0 wrap-anywhere text-muted-foreground">{row.name}</dt>
                                <dd className="min-w-0 wrap-anywhere whitespace-pre-wrap">
                                    {row.value || t('values.empty')}
                                </dd>
                            </div>
                        ))}
                    </dl>
                )}
                <p className="font-medium">{t('assistant.step.json')}</p>
                <pre className="overflow-x-auto rounded bg-muted p-2">{JSON.stringify(part.input, null, 2)}</pre>
                {sent !== null && (
                    <>
                        <p className="font-medium">{t('assistant.step.sent')}</p>
                        <pre className="overflow-x-auto rounded bg-muted p-2">{sent}</pre>
                    </>
                )}
            </CollapsibleContent>
        </Collapsible>
    );
}
