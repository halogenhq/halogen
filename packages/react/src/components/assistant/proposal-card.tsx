import type { ApprovalsWrite, Proposal, ToolMessagePart } from '@halogenhq/core';
import { Link } from '@inertiajs/react';
import { CheckIcon, XIcon } from 'lucide-react';
import { useId, useState } from 'react';
import { Pairs } from '@/components/assistant/pairs';
import { Button } from '@/components/patterns/button';
import { Segment, Segmented } from '@/components/patterns/segmented';
import { Item, ItemActions, ItemContent, ItemDescription, ItemFooter, ItemTitle } from '@/components/ui/item';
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
    const [decided, setDecided] = useState<Record<string, string>>({});
    const send = (approved: (id: string) => boolean) => {
        const [first, ...rest] = calls.map((call) => ({
            id: call.approval!.id,
            approved: approved(call.approval!.id),
        }));
        onAnswer([first, ...rest]);
    };
    const decide = (id: string, answer: string) => {
        const next = { ...decided, [id]: answer };
        setDecided(next);
        if (calls.every((call) => next[call.approval!.id])) send((answered) => next[answered] === 'approve');
    };
    const alone = calls.length === 1;
    return (
        <section aria-label={t('assistant.proposal.heading')} className="flex flex-col gap-2">
            {calls.map((call, index) => {
                const proposal = call.approval?.descriptor;
                if (!proposal) return null;
                const { id } = call.approval!;
                const summary = `${summaries}-${index}`;
                const answer = decided[id] ?? '';
                return (
                    <Item key={call.toolCallId} variant="outline" size="sm">
                        <ItemContent className="min-w-0 basis-full gap-2">
                            <ItemTitle id={summary} className="line-clamp-none">
                                {proposal.summary}
                            </ItemTitle>
                            <ProposalRecords proposal={proposal} />
                            <ProposalValues proposal={proposal} />
                        </ItemContent>
                        <ItemFooter className="flex-wrap">
                            {proposal.undoable !== undefined && (
                                <ItemDescription>
                                    {t(
                                        proposal.undoable
                                            ? 'assistant.proposal.undoable'
                                            : 'assistant.proposal.not_undoable',
                                    )}
                                </ItemDescription>
                            )}
                            <ItemActions className="ms-auto">
                                {alone ? (
                                    <>
                                        <Button
                                            size="sm"
                                            variant="outline"
                                            aria-describedby={summary}
                                            onClick={() => send(() => false)}
                                        >
                                            {t('assistant.proposal.decline')}
                                        </Button>
                                        <Button
                                            size="sm"
                                            variant={proposal.destructive ? 'destructive' : 'default'}
                                            aria-describedby={summary}
                                            onClick={() => send(() => true)}
                                        >
                                            {t('assistant.proposal.approve')}
                                        </Button>
                                    </>
                                ) : (
                                    <Segmented
                                        size="sm"
                                        aria-labelledby={summary}
                                        value={answer}
                                        onValueChange={(next) => decide(id, next)}
                                    >
                                        <Segment value="decline" aria-describedby={summary}>
                                            {answer === 'decline' && <XIcon data-icon="inline-start" />}
                                            {t('assistant.proposal.decline')}
                                        </Segment>
                                        <Segment value="approve" aria-describedby={summary}>
                                            {answer === 'approve' && <CheckIcon data-icon="inline-start" />}
                                            {t('assistant.proposal.approve')}
                                        </Segment>
                                    </Segmented>
                                )}
                            </ItemActions>
                        </ItemFooter>
                    </Item>
                );
            })}
            {!alone && (
                <div className="flex justify-end gap-2">
                    <Button size="sm" variant="outline" onClick={() => send(() => false)}>
                        {t('assistant.proposal.decline_all')}
                    </Button>
                    <Button
                        size="sm"
                        variant={
                            calls.some((call) => call.approval?.descriptor?.destructive) ? 'destructive' : 'default'
                        }
                        onClick={() => send(() => true)}
                    >
                        {t('assistant.proposal.approve_all')}
                    </Button>
                </div>
            )}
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
        return named[0].description ? <ItemDescription>{named[0].description}</ItemDescription> : null;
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
    const { changes = [], input = [] } = proposal;
    if (changes.length + input.length === 0) return null;
    const text = (value: unknown) => {
        if (value === null || value === undefined || value === '') return t('values.empty');
        return typeof value === 'string' ? value : JSON.stringify(value);
    };
    return (
        <Pairs
            pairs={[
                ...changes.map((change) => ({
                    name: `change-${change.field}`,
                    label: change.label,
                    value: change.masked
                        ? t('assistant.proposal.masked', { new: text(change.new) })
                        : t('assistant.proposal.change', { old: text(change.old), new: text(change.new) }),
                })),
                ...input.map(({ field, label, value }) => ({ name: `input-${field}`, label, value: text(value) })),
            ]}
        />
    );
}
