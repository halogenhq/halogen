import type { Step } from '@halogenhq/core';
import { cn } from 'cn';
import { CheckIcon } from 'lucide-react';
import { createContext, use, useState, type ReactNode } from 'react';
import { announce } from '@ui-sdk/core';
import { Icon } from '@/components/icon';
import { SubmitButton } from '@/components/submit-button';
import { Button } from '@/components/ui/button';
import { useQueryKey } from '@/hooks/use-query-key';
import { useTranslator } from '@/lib/i18n';

/**
 * The buttons of the form that holds a wizard: its `submit` buttons, which the wizard shows on its last step in place
 * of "Next", and its `cancel` button, which it shows on every step. A form that isn't the page's, such as an action's
 * modal, sets `local`: its wizard keeps the open step to itself rather than in the URL.
 */
export const WizardActions = createContext<{ submit: ReactNode; cancel: ReactNode; local?: boolean } | null>(null);

type Props = {
    /** The steps, each with the names of its fields and how many of them have an error. */
    steps: { step: Step; fields: string[]; errors: number }[];
    /** Renders a step's components. */
    renderStep: (step: Step) => ReactNode;
    /** Validates the fields named `only` on the server, then calls `onValid`. Without it, "Next" doesn't wait. */
    validate?: (only: string[], onValid: () => void) => void;
    /** Whether `validate` waits for the server. */
    validating: boolean;
    /** Whether the form's save waits for the server. */
    processing: boolean;
};

/**
 * A form filled in one step at a time, which opens the step that the URL's `step` names, or the first in a `local`
 * form. "Next" opens the next step once the server finds the step's fields valid, and otherwise shows their errors;
 * the last step shows the form's submit buttons instead. A step the user reached before opens from the list of steps.
 * A save whose errors are all on other steps opens the first of those, so that its errors show and take the focus.
 */
export function WizardLayout({ steps, renderStep, validate, validating, processing }: Props) {
    const t = useTranslator();
    const actions = use(WizardActions);
    const keys = steps.map(({ step }) => step.key);
    const queried = useQueryKey('step', keys);
    const [step, setStep] = useState(keys[0]);
    const [open, setOpen] = actions?.local ? [keys.includes(step) ? step : keys[0], setStep] : queried;
    const index = Math.max(0, keys.indexOf(open));
    const [reached, setReached] = useState(index);
    const [saving, setSaving] = useState(processing);

    const go = (to: number) => {
        setOpen(keys[to]);
        setReached((reached) => Math.max(reached, to));
        announce(t('forms.wizard.step', { current: to + 1, total: steps.length, label: steps[to].step.label }));
    };

    if (processing !== saving) {
        setSaving(processing);
        const failing = steps.findIndex(({ errors }) => errors > 0);
        if (!processing && failing >= 0 && steps[index].errors === 0) setOpen(keys[failing]);
    }

    const next = () => {
        const { fields } = steps[index];
        if (validate && fields.length > 0) {
            validate(fields, () => go(index + 1));
        } else {
            go(index + 1);
        }
    };
    const last = index === steps.length - 1;

    return (
        <div className="flex flex-col gap-6">
            <nav aria-label={t('forms.wizard.steps')}>
                <ol className="flex flex-wrap gap-x-6 gap-y-3">
                    {steps.map(({ step, errors }, position) => (
                        <li key={step.key}>
                            <button
                                type="button"
                                disabled={position > reached}
                                aria-current={position === index ? 'step' : undefined}
                                onClick={() => go(position)}
                                className="flex items-center gap-3 rounded-md text-start focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring disabled:cursor-default"
                            >
                                <span
                                    className={cn(
                                        'flex size-8 shrink-0 items-center justify-center rounded-full border text-sm font-medium [&_svg]:size-4',
                                        position === index && 'border-primary bg-primary text-primary-foreground',
                                        position < index && 'border-primary text-primary-text',
                                        position > index && 'text-muted-foreground',
                                        errors > 0 && 'border-destructive bg-transparent text-destructive',
                                    )}
                                >
                                    {position < index && errors === 0 ? (
                                        <CheckIcon />
                                    ) : step.icon ? (
                                        <Icon name={step.icon} />
                                    ) : (
                                        position + 1
                                    )}
                                </span>
                                <span className="flex flex-col">
                                    <span
                                        className={cn(
                                            'text-sm font-medium',
                                            position > index && 'text-muted-foreground',
                                        )}
                                    >
                                        {step.label}
                                    </span>
                                    {step.description && (
                                        <span className="text-xs text-muted-foreground">{step.description}</span>
                                    )}
                                    {errors > 0 && (
                                        <span className="text-xs text-destructive">
                                            {t('forms.layouts.errors', { count: errors })}
                                        </span>
                                    )}
                                </span>
                            </button>
                        </li>
                    ))}
                </ol>
            </nav>
            <div key={open}>{renderStep(steps[index].step)}</div>
            <div className="flex flex-wrap gap-2">
                {index > 0 && (
                    <Button type="button" variant="outline" onClick={() => go(index - 1)}>
                        {t('forms.wizard.back')}
                    </Button>
                )}
                {last ? (
                    actions?.submit
                ) : (
                    // The form's default button, so that Enter in a field goes to the next step rather than saving.
                    <SubmitButton
                        pending={validating}
                        onClick={(event) => {
                            event.preventDefault();
                            next();
                        }}
                    >
                        {t('forms.wizard.next')}
                    </SubmitButton>
                )}
                {actions?.cancel}
            </div>
        </div>
    );
}
