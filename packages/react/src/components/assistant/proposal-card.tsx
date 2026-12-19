import type { ActivityChange, ApprovalsWrite, Proposal, ProposalInput, ToolMessagePart } from '@halogenhq/core';
import { colorClass } from '@halogenhq/core';
import { Link } from '@inertiajs/react';
import { useId, useState } from 'react';
import { controlSurface } from '@/components/fields/control-state';
import { Button } from '@/components/ui/button';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

// The records that a card names before it counts the rest.
const NAMED_RECORDS = 5;

// The proposals of a step, which wait in the conversation, not in a modal, so that the page goes on working beside
// them. Their words are the server's: what each writes in a line, its records with the line that tells each apart, each
// field from its old value to the proposed one, the values that an action runs with, shown as text, and whether it can
// be undone. A proposal's Approve and Decline are described by its line, which tells them from another proposal's.
export function ProposalCard({
    calls,
    onAnswer,
}: {
    calls: ToolMessagePart[];
    onAnswer: (answers: ApprovalsWrite['answers']) => void;
}) {
    const t = useTranslator();
    const summaries = useId();
    const summary = (call: ToolMessagePart) => `${summaries}-${calls.indexOf(call)}`;
    // The step goes on once each of its proposals is answered, so a call's own answer waits for the others', and all
    // of them leave in one request.
    const [decided, setDecided] = useState<Record<string, boolean>>({});
    const send = (approved: (id: string) => boolean) => {
        const [first, ...rest] = calls.map((call) => ({
            id: call.approval!.id,
            approved: approved(call.approval!.id),
        }));
        onAnswer([first, ...rest]);
    };
    const decide = (id: string, approved: boolean) => {
        const next = { ...decided, [id]: approved };
        setDecided(next);
        if (calls.every((call) => next[call.approval!.id] !== undefined)) send((answered) => next[answered]!);
    };
    return (
        <section aria-label={t('assistant.proposal.heading')} className="flex flex-col gap-3 rounded-lg border p-3">
            {calls.map((call) => {
                const proposal = call.approval?.descriptor;
                if (!proposal) return null;
                return (
                    <div key={call.toolCallId} className="flex flex-col gap-2">
                        <p
                            id={summary(call)}
                            className={cn('font-medium', proposal.destructive && colorClass('danger', 'text'))}
                        >
                            {proposal.summary}
                        </p>
                        <ProposalRecords proposal={proposal} />
                        {proposal.changes && proposal.changes.length > 0 && (
                            <dl className="flex flex-col gap-1">
                                {proposal.changes.map((change) => (
                                    <Change key={change.field} change={change} />
                                ))}
                            </dl>
                        )}
                        {proposal.input && proposal.input.length > 0 && (
                            <dl className="flex flex-col gap-1">
                                {proposal.input.map((input) => (
                                    <InputValue key={input.field} input={input} />
                                ))}
                            </dl>
                        )}
                        {proposal.undoable !== undefined && (
                            <p className="text-muted-foreground">
                                {t(
                                    proposal.undoable
                                        ? 'assistant.proposal.undoable'
                                        : 'assistant.proposal.not_undoable',
                                )}
                            </p>
                        )}
                        {calls.length > 1 && (
                            <div className="flex gap-2">
                                <Button
                                    size="sm"
                                    aria-pressed={decided[call.approval!.id] === true}
                                    aria-describedby={summary(call)}
                                    className={cn(
                                        'h-control-sm',
                                        decided[call.approval!.id] === true
                                            ? colorClass('primary', 'solid')
                                            : controlSurface,
                                    )}
                                    variant={decided[call.approval!.id] === true ? 'default' : 'outline'}
                                    onClick={() => decide(call.approval!.id, true)}
                                >
                                    {t('assistant.proposal.approve')}
                                </Button>
                                <Button
                                    size="sm"
                                    aria-pressed={decided[call.approval!.id] === false}
                                    aria-describedby={summary(call)}
                                    className={cn(
                                        'h-control-sm',
                                        decided[call.approval!.id] === false
                                            ? colorClass('primary', 'solid')
                                            : controlSurface,
                                    )}
                                    variant={decided[call.approval!.id] === false ? 'default' : 'outline'}
                                    onClick={() => decide(call.approval!.id, false)}
                                >
                                    {t('assistant.proposal.decline')}
                                </Button>
                            </div>
                        )}
                    </div>
                );
            })}
            <div className="flex gap-2">
                <Button
                    size="sm"
                    className={cn('h-control-sm', colorClass('primary', 'solid'))}
                    aria-describedby={calls.length === 1 ? summary(calls[0]) : undefined}
                    onClick={() => send(() => true)}
                >
                    {t(calls.length > 1 ? 'assistant.proposal.approve_all' : 'assistant.proposal.approve')}
                </Button>
                <Button
                    size="sm"
                    variant="outline"
                    className={cn('h-control-sm', controlSurface)}
                    aria-describedby={calls.length === 1 ? summary(calls[0]) : undefined}
                    onClick={() => send(() => false)}
                >
                    {t(calls.length > 1 ? 'assistant.proposal.decline_all' : 'assistant.proposal.decline')}
                </Button>
            </div>
        </section>
    );
}

// Whether its summary already names its one record, as `Publish “Rust in production”`.
export function namesItsRecord(proposal: Proposal): boolean {
    return proposal.records.length === 1 && (proposal.count ?? 1) === 1;
}

// A proposal's records, each with the first line that tells it apart, and how many more the approval writes. The one
// record that the summary names keeps its line alone.
export function ProposalRecords({ proposal }: { proposal: Proposal }) {
    const t = useTranslator();
    const named = proposal.records.slice(0, NAMED_RECORDS);
    // The approval runs on every record that the proposal froze, so the card counts those it doesn't name.
    const unnamed = (proposal.count ?? proposal.records.length) - named.length;
    if (named.length === 0) return null;
    if (namesItsRecord(proposal)) {
        return named[0].description ? <p className="text-muted-foreground">{named[0].description}</p> : null;
    }
    return (
        // A gap between the links keeps each a 24 px target, which stacked lines of text aren't.
        <ul className="flex list-disc flex-col gap-2 ps-5">
            {named.map((record, index) => (
                <li key={index}>
                    {record.url ? (
                        <Link className="link-underline" href={record.url}>
                            {record.title}
                        </Link>
                    ) : (
                        record.title
                    )}
                    {record.description && <p className="truncate text-muted-foreground">{record.description}</p>}
                </li>
            ))}
            {unnamed > 0 && (
                <li className="text-muted-foreground">{t('assistant.proposal.more', { count: unnamed })}</li>
            )}
        </ul>
    );
}

function useText() {
    const t = useTranslator();
    return (value: unknown) => {
        if (value === null || value === undefined || value === '') return t('values.empty');
        return typeof value === 'string' ? value : JSON.stringify(value);
    };
}

// A secret field shows the value that the approval writes, which the model wrote, and keeps the one before hidden.
function Change({ change }: { change: ActivityChange }) {
    const t = useTranslator();
    const text = useText();
    return (
        <div className="flex gap-3">
            <dt className="shrink-0 text-muted-foreground">{change.label}</dt>
            <dd className="min-w-0 break-words whitespace-pre-wrap">
                {change.masked
                    ? t('assistant.proposal.masked', { new: text(change.new) })
                    : t('assistant.proposal.change', { old: text(change.old), new: text(change.new) })}
            </dd>
        </div>
    );
}

function InputValue({ input }: { input: ProposalInput }) {
    const text = useText();
    return (
        <div className="flex gap-3">
            <dt className="shrink-0 text-muted-foreground">{input.label}</dt>
            <dd className="min-w-0 break-words whitespace-pre-wrap">{text(input.value)}</dd>
        </div>
    );
}
