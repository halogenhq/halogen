import {
    type ApprovalsWrite,
    type ConversationMessage,
    type ToolApproval,
    type ToolMessagePart,
    type ToolSummary,
} from '@halogenhq/core';
import { argumentRows, stepLine, toolCall, undoTimeLeft } from '@halogenhq/core/assistant';
import { renderAnswer } from '@halogenhq/core/markdown';
import { Link } from '@inertiajs/react';
import { announce } from '@ui-sdk/core';
import { CheckIcon, CircleSlashIcon, Undo2Icon, UserRoundCheckIcon, UserRoundXIcon, XIcon } from 'lucide-react';
import { Fragment, useEffect, useId, useMemo, useRef, useState, type ComponentProps, type Ref } from 'react';
import { Pairs } from '@/components/assistant/pairs';
import { namesItsRecord, ProposalCard, ProposalRecords } from '@/components/assistant/proposal-card';
import { NotificationActions } from '@/components/notification-actions';
import { Spinner } from '@/components/patterns/spinner';
import { Suspense } from '@/components/suspense';
import { Bubble, BubbleContent } from '@/components/ui/bubble';
import { CodeBlock, CodeBlockContent, CodeBlockHeader, CodeBlockTitle } from '@/components/ui/code-block';
import { MessageContent, Message as MessageRow } from '@/components/ui/message';
import {
    Trace,
    TraceCollapsible,
    TraceCollapsibleContent,
    TraceCollapsibleTrigger,
    TraceIcon,
    TraceLine,
    TraceTitle,
} from '@/components/ui/trace';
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

type Block = { type: 'text'; text: string; streaming: boolean } | { type: 'steps'; calls: ToolMessagePart[] };

// The message's texts and its runs of calls, in order. A call that waits for an answer is in the card, not among the
// steps, and one that shows a screen ends its run, so that the screen follows its line.
function blocksOf({ parts }: ConversationMessage): Block[] {
    const blocks: Block[] = [];
    let open = false;
    for (const part of parts) {
        if (part.type === 'text' && part.text.trim() !== '') {
            blocks.push({ type: 'text', text: part.text, streaming: part.state === 'streaming' });
            open = false;
        } else if (part.type === 'dynamic-tool' && part.state !== 'approval-requested') {
            const last = blocks.at(-1);
            if (open && last?.type === 'steps') last.calls.push(part);
            else blocks.push({ type: 'steps', calls: [part] });
            open = !(part.output && 'screen' in part.output);
        }
    }
    return blocks;
}

// A message under a heading of its own: the user's text as typed, or the assistant's text as Markdown, a line for each
// call, and one card for the proposals that wait. The card goes once it is answered, and the line that takes its place
// takes the focus that nothing else holds, again as the run's stream draws the message anew, until the stream ends.
export function Message({ message, reading = false, conversation, conversationsUrl, onAnswer }: Props) {
    const t = useTranslator();
    const waiting = message.parts.filter(
        (part): part is ToolMessagePart => part.type === 'dynamic-tool' && part.state === 'approval-requested',
    );
    const answered = useRef<string | null>(null);
    useEffect(() => {
        if (!reading) answered.current = null;
    }, [reading]);
    const focusAnswered = (call: string) => (line: HTMLElement | null) => {
        const focused = document.activeElement;
        if (line && answered.current === call && (!focused || focused.contains(line))) line.focus();
    };
    const blocks = blocksOf(message);
    if (message.role === 'user') {
        return (
            <MessageRow align="end" role="article">
                <MessageContent>
                    <h3 className="sr-only">{t('assistant.you')}</h3>
                    {blocks.map(
                        (block, index) =>
                            block.type === 'text' && (
                                <Bubble key={index} align="end" variant="muted">
                                    <BubbleContent className="whitespace-pre-wrap">{block.text}</BubbleContent>
                                </Bubble>
                            ),
                    )}
                </MessageContent>
            </MessageRow>
        );
    }
    const running = reading || message.metadata.status === 'running';
    // A provider may end a step with no text and no call, as on a refusal that it drops, which would otherwise show nothing.
    const isEmpty = message.metadata.status === 'completed' && blocks.length === 0 && waiting.length === 0;
    return (
        <MessageRow role="article">
            <MessageContent className="gap-4">
                <h3 className="sr-only">{t('assistant.title')}</h3>
                {blocks.map((block, index) =>
                    block.type === 'text' ? (
                        // Drawing Markdown reads the whole text, so drawing it as each word comes costs more the longer
                        // the answer grows, and a long one holds the page. The text shows as it comes, and as Markdown
                        // once it ends.
                        reading && block.streaming ? (
                            <p key={index} className="whitespace-pre-wrap">
                                {block.text}
                            </p>
                        ) : (
                            <Answer key={index} text={block.text} />
                        )
                    ) : (
                        <Fragment key={index}>
                            <Trace>
                                {block.calls.map((call) => (
                                    <Fragment key={call.toolCallId}>
                                        {call.approval?.approved !== undefined && (
                                            <Answered ref={focusAnswered(call.toolCallId)} approval={call.approval} />
                                        )}
                                        <Step
                                            part={call}
                                            running={running}
                                            conversation={conversation}
                                            conversationsUrl={conversationsUrl}
                                        />
                                    </Fragment>
                                ))}
                            </Trace>
                            {conversation && <Screen call={block.calls.at(-1)!} conversation={conversation} />}
                        </Fragment>
                    ),
                )}
                {waiting.length > 0 && (
                    <ProposalCard
                        calls={waiting}
                        onAnswer={(answers) => {
                            answered.current = waiting[0].toolCallId;
                            onAnswer(answers);
                        }}
                    />
                )}
                {isEmpty && <p className="text-muted-foreground">{t('assistant.no_answer')}</p>}
            </MessageContent>
        </MessageRow>
    );
}

function Screen({ call, conversation }: { call: ToolMessagePart; conversation: string }) {
    if (!call.output || !('screen' in call.output)) return null;
    return (
        <Suspense>
            <ScreenOutput view={call.output.screen} conversation={conversation} toolCall={call.toolCallId} />
        </Suspense>
    );
}

// The model writes Markdown, which core draws without images, HTML or links out of the panel.
function Answer({ text }: { text: string }) {
    const { path } = usePanel();
    const html = useMemo(() => renderAnswer(text, path), [text, path]);
    return <div className="rich-content" dangerouslySetInnerHTML={{ __html: html }} />;
}

// The trigger of a line that opens. The registry's chevron points right in either direction of reading.
function LineTrigger(props: ComponentProps<typeof TraceCollapsibleTrigger>) {
    return (
        <TraceCollapsibleTrigger
            className="min-h-6 rtl:not-aria-expanded:*:data-[slot=trace-icon]:-scale-x-100"
            {...props}
        />
    );
}

// The user's answer to a proposal, which stays as one line once its card goes, and opens to the records that it named.
function Answered({ ref, approval }: { ref?: Ref<HTMLElement>; approval: ToolApproval }) {
    const t = useTranslator();
    const proposal = approval.descriptor;
    if (!proposal) return null;
    const line = (
        <>
            <TraceIcon>{approval.approved ? <UserRoundCheckIcon /> : <UserRoundXIcon />}</TraceIcon>
            <TraceTitle className="whitespace-normal">
                {t(approval.approved ? 'assistant.proposal.approved' : 'assistant.proposal.declined', {
                    proposal: proposal.summary,
                })}
            </TraceTitle>
        </>
    );
    const opens = proposal.records.length > 0 && (!namesItsRecord(proposal) || !!proposal.records[0].description);
    if (!opens) {
        return (
            <TraceLine ref={ref as Ref<HTMLSpanElement>} tabIndex={-1} className="outline-none">
                {line}
            </TraceLine>
        );
    }
    return (
        <TraceCollapsible>
            <LineTrigger ref={ref as Ref<HTMLButtonElement>}>
                <TraceLine>{line}</TraceLine>
            </LineTrigger>
            <TraceCollapsibleContent>
                <ProposalRecords proposal={proposal} />
            </TraceCollapsibleContent>
        </TraceCollapsible>
    );
}

// Whether a step's Undo is still open, until its time passes on an open page too.
function useUndoIsOpen(summary: ToolSummary | undefined): boolean {
    const undo = summary?.undone ? undefined : summary?.undo;
    const [now, setNow] = useState(() => Date.now());
    useEffect(() => {
        if (!undo) return;
        const timer = setTimeout(() => setNow(Date.now()), undoTimeLeft(undo, Date.now()));
        return () => clearTimeout(timer);
    }, [undo]);
    return !!undo && undoTimeLeft(undo, now) > 0;
}

// One line on what a call did, with the Undo of an action that offers one. Once the call ends, the line opens to the
// records that it read or wrote, its arguments as rows, then as JSON, and what the AI provider received.
function Step({
    part,
    running,
    conversation,
    conversationsUrl,
}: {
    part: ToolMessagePart;
    // Whether the message's run still works. A call that it left behind works no more.
    running: boolean;
    conversation: string | undefined;
    conversationsUrl: string;
}) {
    const t = useTranslator();
    const { path } = usePanel();
    const [sent, setSent] = useState<string | null>(null);
    // Undo leaves with its press, and comes back when the server failed and kept it.
    const [pressed, setPressed] = useState(false);
    const trigger = useRef<HTMLButtonElement>(null);
    const output = part.output;
    const summary = output && 'summary' in output ? output : undefined;
    const undone = summary?.undone;
    const undo = summary?.undo?.action;
    const isOpen = useUndoIsOpen(summary) && !pressed;
    const actions = summary?.notification?.actions?.filter((action) => action.name !== undo || isOpen) ?? [];
    // A done step says what it did, as "Read 8 posts", and a screen's own title heads its card below.
    const did =
        (output && 'summary' in output && output.summary) ||
        (output && 'screen' in output && t('assistant.did.showed')) ||
        part.title ||
        part.toolName;
    const text = stepLine(t, did, undone);
    const shown = useRef(undone);
    useEffect(() => {
        if (undone && !shown.current) announce(text);
        shown.current = undone;
    }, [undone, text]);
    const error = useId();
    const failed = part.state === 'output-error';
    const working =
        running &&
        (part.state === 'input-available' ||
            (part.state === 'approval-responded' && part.approval?.approved !== false));
    const line = (
        <TraceLine status={working ? 'running' : failed ? 'error' : undefined}>
            <TraceIcon>
                {working ? (
                    <Spinner />
                ) : failed ? (
                    <XIcon />
                ) : part.state !== 'output-available' ? (
                    <CircleSlashIcon />
                ) : undone && undone.restored > 0 ? (
                    <Undo2Icon />
                ) : (
                    <CheckIcon />
                )}
            </TraceIcon>
            <TraceTitle className="whitespace-normal">{text}</TraceTitle>
        </TraceLine>
    );
    if (working) return line;
    const rows = argumentRows(part.input);
    return (
        <TraceCollapsible
            onOpenChange={(open) => {
                if (!open || sent !== null || !conversation) return;
                toolCall(conversationsUrl, conversation, part.toolCallId).then(
                    (call) => setSent(JSON.stringify(call.result, null, 2)),
                    () => {},
                );
            }}
        >
            <LineTrigger ref={trigger} aria-describedby={failed ? error : undefined}>
                {line}
            </LineTrigger>
            {/* The error describes the line rather than running on in its name. */}
            {failed && (
                <span id={error} className="sr-only">
                    {part.errorText}
                </span>
            )}
            {actions.length > 0 && (
                <div className="flex flex-wrap items-center gap-3 ps-6">
                    <NotificationActions
                        actions={actions}
                        panelPath={path}
                        onAction={(action, _event, run) => {
                            // Its step takes the focus that Undo had.
                            if (action.name === undo) {
                                trigger.current?.focus();
                                setPressed(true);
                            }
                            run?.();
                        }}
                        onFailure={(action) => {
                            if (action.name === undo) setPressed(false);
                        }}
                    />
                </div>
            )}
            <TraceCollapsibleContent className="flex flex-col gap-3">
                {part.errorText && <p>{part.errorText}</p>}
                {summary?.records && summary.records.length > 0 && (
                    <ul className="flex flex-col">
                        {summary.records.map((record, index) => (
                            // Each line is a target's height, since the links stack.
                            <li key={index} className="flex min-h-6 items-center pointer-coarse:min-h-11">
                                {record.url ? (
                                    <Link className="underline underline-offset-4" href={record.url}>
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
                    <Pairs
                        pairs={rows.map(({ name, value }) => ({
                            name,
                            label: name,
                            value: value || t('values.empty'),
                        }))}
                    />
                )}
                <Json title={t('assistant.step.json')} value={JSON.stringify(part.input, null, 2)} />
                {sent !== null && <Json title={t('assistant.step.sent')} value={sent} />}
            </TraceCollapsibleContent>
        </TraceCollapsible>
    );
}

function Json({ title, value }: { title: string; value: string }) {
    return (
        <CodeBlock size="sm">
            <CodeBlockHeader>
                <CodeBlockTitle>{title}</CodeBlockTitle>
            </CodeBlockHeader>
            <CodeBlockContent wrap aria-label={title} className="max-h-64">
                {value}
            </CodeBlockContent>
        </CodeBlock>
    );
}
