import type { ActivityChange, ApprovalsWrite, Component, Proposal, ToolMessagePart } from '@halogenhq/core';
import { colorClass } from '@halogenhq/core';
import { amountText, changeOptionLabel, changeParts } from '@halogenhq/core/activity';
import { Link } from '@inertiajs/react';
import { useId, useState } from 'react';
import { PartsOfChange } from '@/components/activity/activity-changes';
import { Pairs } from '@/components/assistant/pairs';
import { Button } from '@/components/patterns/button';
import { Card, CardContent } from '@/components/ui/card';
import { cn } from '@/lib/cn';
import { useFormattingLocale } from '@/lib/format';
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
        if (calls.every((call) => next[call.approval!.id] !== undefined)) send((answered) => next[answered]);
    };
    const alone = calls.length === 1;
    return (
        <section aria-label={t('assistant.proposal.heading')} className="p-px">
            <Card size="sm">
                {calls.map((call, index) => {
                    const proposal = call.approval?.descriptor;
                    if (!proposal) return null;
                    const { id } = call.approval!;
                    return (
                        <CardContent key={call.toolCallId} className="flex flex-col gap-2">
                            <p
                                id={`${summaries}-${index}`}
                                className={cn('font-semibold', proposal.destructive && colorClass('danger', 'text'))}
                            >
                                {proposal.summary}
                            </p>
                            <ProposalRecords proposal={proposal} />
                            <ProposalValues proposal={proposal} />
                            {proposal.undoable !== undefined && (
                                <p className="text-muted-foreground">
                                    {t(
                                        proposal.undoable
                                            ? 'assistant.proposal.undoable'
                                            : 'assistant.proposal.not_undoable',
                                    )}
                                </p>
                            )}
                            {!alone && (
                                <div className="flex gap-2">
                                    {[true, false].map((approved) => (
                                        <Button
                                            key={String(approved)}
                                            size="sm"
                                            variant={decided[id] === approved ? 'default' : 'outline'}
                                            aria-pressed={decided[id] === approved}
                                            aria-describedby={`${summaries}-${index}`}
                                            onClick={() => decide(id, approved)}
                                        >
                                            {t(approved ? 'assistant.proposal.approve' : 'assistant.proposal.decline')}
                                        </Button>
                                    ))}
                                </div>
                            )}
                        </CardContent>
                    );
                })}
                <CardContent className="flex gap-2">
                    <Button
                        size="sm"
                        aria-describedby={alone ? `${summaries}-0` : undefined}
                        onClick={() => send(() => true)}
                    >
                        {t(alone ? 'assistant.proposal.approve' : 'assistant.proposal.approve_all')}
                    </Button>
                    <Button
                        size="sm"
                        variant="outline"
                        aria-describedby={alone ? `${summaries}-0` : undefined}
                        onClick={() => send(() => false)}
                    >
                        {t(alone ? 'assistant.proposal.decline' : 'assistant.proposal.decline_all')}
                    </Button>
                </CardContent>
            </Card>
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
                        <Link className="underline underline-offset-4" href={record.url}>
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

// Each field from its old value to the proposed one, then what an action runs with. A secret field shows the value that
// the approval writes, which the model wrote, and keeps the one before hidden.
function ProposalValues({ proposal }: { proposal: Proposal }) {
    const t = useTranslator();
    const locale = useFormattingLocale();
    const { changes = [], input = [] } = proposal;
    if (changes.length + input.length === 0) return null;
    const text = (value: unknown, field?: Component) => {
        if (value === null || value === undefined || value === '') return t('values.empty');
        return amountText(field, value, locale) ?? (typeof value === 'string' ? value : JSON.stringify(value));
    };
    const valueOf = (change: ActivityChange) => {
        if (change.masked) return t('assistant.proposal.masked', { new: text(change.new, change.component) });
        const parts = changeParts(change, t, locale);
        if (parts) return <PartsOfChange parts={parts} />;
        const [old, current] = [change.old, change.new].map((value) =>
            text(changeOptionLabel(change, value) ?? value, change.component),
        );
        return t('assistant.proposal.change', { old, new: current });
    };
    return (
        <Pairs
            pairs={[
                ...changes.map((change) => ({
                    name: `change-${change.field}`,
                    label: change.label,
                    value: valueOf(change),
                })),
                ...input.map(({ field, label, value, component }) => ({
                    name: `input-${field}`,
                    label,
                    value: text(value, component),
                })),
            ]}
        />
    );
}
