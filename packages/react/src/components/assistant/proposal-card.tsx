import type { ActivityChange, ApprovalsWrite, ProposalInput, ToolMessagePart } from '@halogenhq/core';
import { colorClass } from '@halogenhq/core';
import { controlSurface } from '@/components/fields/control-state';
import { Button } from '@/components/ui/button';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

// The proposals of a step, which wait in the conversation, not in a modal, so that the page goes on working beside
// them. Their words are the server's: the action, its records, each field from its old value to the proposed one, and
// the values that an action runs with, shown as text.
export function ProposalCard({
    calls,
    onAnswer,
}: {
    calls: ToolMessagePart[];
    onAnswer: (answers: ApprovalsWrite['answers']) => void;
}) {
    const t = useTranslator();
    const answer = (approved: boolean, chosen = calls) => {
        const [first, ...rest] = chosen.map((call) => ({ id: call.approval!.id, approved }));
        onAnswer([first, ...rest]);
    };
    return (
        <section aria-label={t('assistant.proposal.heading')} className="flex flex-col gap-3 rounded-lg border p-3">
            {calls.map((call) => {
                const proposal = call.approval?.descriptor;
                if (!proposal) return null;
                // The approval runs on every record that the proposal froze, so the card counts those it doesn't name.
                const unnamed = (proposal.count ?? 0) - proposal.records.length;
                return (
                    <div key={call.toolCallId} className="flex flex-col gap-2">
                        <p className={cn('font-medium', proposal.destructive && colorClass('danger', 'text'))}>
                            {proposal.label}
                        </p>
                        {proposal.records.length > 0 && (
                            // A gap between the links keeps each a 24 px target, which stacked lines of text aren't.
                            <ul className="flex list-disc flex-col gap-2 ps-5">
                                {proposal.records.map((record, index) => (
                                    <li key={index}>
                                        {record.url ? (
                                            <a className="link-underline" href={record.url}>
                                                {record.title}
                                            </a>
                                        ) : (
                                            record.title
                                        )}
                                    </li>
                                ))}
                                {unnamed > 0 && (
                                    <li className="text-muted-foreground">
                                        {t('assistant.proposal.more', { count: unnamed })}
                                    </li>
                                )}
                            </ul>
                        )}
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
                        {calls.length > 1 && (
                            <div className="flex gap-2">
                                <Button
                                    size="sm"
                                    className={cn('h-control-sm', colorClass('primary', 'solid'))}
                                    onClick={() => answer(true, [call])}
                                >
                                    {t('assistant.proposal.approve')}
                                </Button>
                                <Button
                                    size="sm"
                                    variant="outline"
                                    className={cn('h-control-sm', controlSurface)}
                                    onClick={() => answer(false, [call])}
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
                    onClick={() => answer(true)}
                >
                    {t(calls.length > 1 ? 'assistant.proposal.approve_all' : 'assistant.proposal.approve')}
                </Button>
                <Button
                    size="sm"
                    variant="outline"
                    className={cn('h-control-sm', controlSurface)}
                    onClick={() => answer(false)}
                >
                    {t(calls.length > 1 ? 'assistant.proposal.decline_all' : 'assistant.proposal.decline')}
                </Button>
            </div>
        </section>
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
