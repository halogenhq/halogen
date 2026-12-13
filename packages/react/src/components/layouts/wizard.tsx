import type { Operation, Step, Wizard } from '@halogenhq/core';
import { stepper } from '@halogenhq/core/stepper';
import { announce } from '@ui-sdk/core';
import { createParts } from '@ui-sdk/react/primitive';
import { CheckIcon } from 'lucide-react';
import { createContext, Fragment, use, useRef, useState, type ReactNode } from 'react';
import { controlSurface } from '@/components/fields/control-state';
import { Icon } from '@/components/icon';
import { SubmitButton } from '@/components/submit-button';
import { Button } from '@/components/ui/button';
import { useFocusFirstError } from '@/hooks/use-focus-first-error';
import { useQueryKey } from '@/hooks/use-query-key';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

const parts = createParts(stepper, { root: 'ol', step: 'button' });

/**
 * The buttons of the form that holds a wizard: its `submit` buttons, which the wizard shows on its last step in place
 * of "Next", labelled as the wizard's `submitLabel` says when it says, and its `cancel` button, which it shows on every
 * step. A form that isn't the page's, such as an action's modal, sets `local`: its wizard keeps the open step to itself
 * rather than in the URL.
 */
export const WizardActions = createContext<{
    submit: (label?: string) => ReactNode;
    cancel: ReactNode;
    local?: boolean;
} | null>(null);

type Props = {
    component: Wizard;
    /** The page's operation: a wizard on the View page shows its steps under one another. */
    operation: Operation;
    /** The steps that show, each with the names of its fields and how many of them have an error. */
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
 * A form filled in one step at a time, which opens the step that the URL's `step` names, or else its `startStep`, or
 * else the first, and in a `local` form, keeps the open step to itself. "Next" opens the next step once the server
 * finds the step's fields valid, and otherwise shows their errors and moves the focus to the first invalid field; the
 * last step shows the form's submit buttons instead. The steps sit in one row of numbered steps, core's `stepper`, one
 * tab stop that the arrow keys move along, which says "Step 2 of 3" below the `md` breakpoint. A step the user reached
 * before opens from the row, and on the pages of `skippableOn`, every step does; one past those is `aria-disabled`,
 * so that the arrows still reach it. A save whose errors are all on other steps opens the first of those, so that its
 * errors show and take the focus. The View page shows every step under one another, since nothing there is filled in.
 */
export function WizardLayout(props: Props) {
    if (props.operation === 'view') {
        return (
            <div className="flex flex-col gap-6">
                {props.steps.map(({ step }) => (
                    <section key={step.key} aria-label={step.label} className="flex flex-col gap-4">
                        <div className="flex flex-col gap-1">
                            <h3 className="text-sm font-semibold">{step.label}</h3>
                            {step.description && <p className="text-xs text-muted-foreground">{step.description}</p>}
                        </div>
                        {props.renderStep(step)}
                    </section>
                ))}
            </div>
        );
    }
    return <SteppedWizard {...props} />;
}

function SteppedWizard({ component, operation, steps, renderStep, validate, validating, processing }: Props) {
    const t = useTranslator();
    const actions = use(WizardActions);
    const keys = steps.map(({ step }) => step.key);
    const start = component.startStep && keys.includes(component.startStep) ? component.startStep : keys[0];
    const queried = useQueryKey('step', keys, { fallback: start });
    const [step, setStep] = useState(start);
    const [open, setOpen] = actions?.local ? [keys.includes(step) ? step : start, setStep] : queried;
    const index = Math.max(0, keys.indexOf(open));
    const skippable = (component.skippableOn ?? []).includes(operation);
    const [reached, setReached] = useState(skippable ? steps.length - 1 : index);
    const [saving, setSaving] = useState(processing);
    // Whether "Next" waits for the server's check of the step, whose errors then take the focus as a save's do.
    const [checking, setChecking] = useState(false);
    const [checked, setChecked] = useState(validating);
    const body = useRef<HTMLDivElement>(null);
    useFocusFirstError(body, checking && validating, steps[index].errors > 0);

    const go = (to: number) => {
        setOpen(keys[to]);
        setReached((reached) => Math.max(reached, to));
        announce(t('forms.wizard.step', { current: to + 1, total: steps.length, label: steps[to].step.label }));
    };

    if (validating !== checked) {
        setChecked(validating);
        if (!validating) setChecking(false);
    }

    if (processing !== saving) {
        setSaving(processing);
        const failing = steps.findIndex(({ errors }) => errors > 0);
        if (!processing && failing >= 0 && steps[index].errors === 0) setOpen(keys[failing]);
    }

    const next = () => {
        const { fields } = steps[index];
        if (validate && fields.length > 0) {
            setChecking(true);
            validate(fields, () => go(index + 1));
        } else {
            go(index + 1);
        }
    };
    const last = index === steps.length - 1;

    return (
        <div className="flex flex-col gap-6">
            <nav aria-label={t('forms.wizard.steps')}>
                <p className="text-sm font-medium @2xl:hidden">
                    {t('forms.wizard.progress', { current: index + 1, total: steps.length })}
                    <span className="text-muted-foreground"> · {steps[index].step.label}</span>
                </p>
                {/* The steps align at their tops, and each connector at the marks' middle, so that a step's errors
                    under its label never move the row. */}
                <parts.Root
                    value={open}
                    onValueChange={(key: string) => go(keys.indexOf(key))}
                    className="hidden items-start gap-3 @2xl:flex"
                >
                    {steps.map(({ step, errors }, position) => (
                        <Fragment key={step.key}>
                            {position > 0 && <li aria-hidden="true" className="mt-4 h-px min-w-4 flex-1 bg-border" />}
                            <li className="min-w-0">
                                <parts.Step
                                    value={step.key}
                                    disabled={position > reached}
                                    className="flex min-w-0 items-center gap-2 rounded-md text-start focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring aria-disabled:cursor-default"
                                >
                                    <StepMark
                                        icon={step.icon}
                                        position={position}
                                        index={index}
                                        errors={errors}
                                        completedIcon={component.completedIcon}
                                    />
                                    <span className="flex min-w-0 flex-col">
                                        <span
                                            className={cn(
                                                'truncate text-sm font-medium',
                                                position > index && 'text-muted-foreground',
                                            )}
                                        >
                                            {step.label}
                                        </span>
                                        {step.description && (
                                            <span className="truncate text-xs text-muted-foreground">
                                                {step.description}
                                            </span>
                                        )}
                                        {errors > 0 && (
                                            <span className="text-xs text-destructive">
                                                {t('forms.layouts.errors', { count: errors })}
                                            </span>
                                        )}
                                    </span>
                                </parts.Step>
                            </li>
                        </Fragment>
                    ))}
                </parts.Root>
            </nav>
            <div key={open} ref={body}>
                {renderStep(steps[index].step)}
            </div>
            <div className="flex flex-wrap gap-2">
                {index > 0 && (
                    <Button
                        type="button"
                        variant="outline"
                        className={cn('h-control', controlSurface)}
                        onClick={() => go(index - 1)}
                    >
                        {t('forms.wizard.back')}
                    </Button>
                )}
                {last ? (
                    actions?.submit(component.submitLabel ?? undefined)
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

/** A step's icon or number in its circle, or once the user has passed it without errors, the completed icon. */
function StepMark({
    icon,
    position,
    index,
    errors,
    completedIcon,
}: {
    icon?: Step['icon'];
    position: number;
    index: number;
    errors: number;
    completedIcon?: Wizard['completedIcon'];
}) {
    const t = useTranslator();
    const completed = position < index && errors === 0;
    return (
        <span
            className={cn(
                'flex size-8 shrink-0 items-center justify-center rounded-full border text-sm font-medium tabular-nums [&_svg]:size-4',
                position === index && 'border-primary bg-primary text-primary-foreground',
                position < index && 'border-primary text-primary-text',
                position > index && 'text-muted-foreground',
                errors > 0 && 'border-destructive bg-transparent text-destructive',
            )}
        >
            {completed ? (
                <>
                    {completedIcon ? (
                        <Icon name={completedIcon} aria-hidden="true" />
                    ) : (
                        <CheckIcon aria-hidden="true" />
                    )}
                    <span className="sr-only">{t('forms.wizard.completed')}</span>
                </>
            ) : icon ? (
                <Icon name={icon} />
            ) : (
                position + 1
            )}
        </span>
    );
}
