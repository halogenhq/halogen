import { Checkbox } from '@/components/ui/checkbox';
import { Field, FieldError, FieldLabel, FieldLegend, FieldSet } from '@/components/ui/field';
import { RadioGroup, RadioGroupItem } from '@/components/ui/radio-group';
import { cn } from '@/lib/cn';

export const toggled = <T,>(list: T[], value: T, on: boolean) =>
    on ? [...list, value] : list.filter((item) => item !== value);

type Props = {
    id: string;
    legend: string;
    all: string;
    some: string;
    options: { value: string; label: string }[];
    // `null` for all of them.
    chosen: string[] | null;
    onChosen: (chosen: string[] | null) => void;
    disabled?: boolean;
    error?: string;
    className?: string;
};

// What a credential covers: all of it, or those that the user picks.
export function Narrowing({ id, legend, all, some, options, chosen, onChosen, disabled, error, className }: Props) {
    return (
        <FieldSet data-invalid={!!error} className="pointer-coarse:has-[>[data-slot=radio-group]]:gap-6">
            <FieldLegend variant="label" id={id}>
                {legend}
            </FieldLegend>
            <RadioGroup
                value={chosen ? 'chosen' : 'all'}
                onValueChange={(value) => onChosen(value === 'chosen' ? [] : null)}
                aria-labelledby={id}
                disabled={disabled}
                className="pointer-coarse:gap-6"
            >
                <RadioChoice id={`${id}-all`} value="all" label={all} />
                <RadioChoice id={`${id}-chosen`} value="chosen" label={some} />
            </RadioGroup>
            {chosen && (
                <div
                    className={cn('flex flex-col gap-2 ps-6 pointer-coarse:gap-6', className)}
                    role="group"
                    aria-labelledby={`${id}-chosen`}
                >
                    {options.map((option) => (
                        <Field key={option.value} orientation="horizontal">
                            <Checkbox
                                id={`${id}-option-${option.value}`}
                                checked={chosen.includes(option.value)}
                                disabled={disabled}
                                onCheckedChange={(on) => onChosen(toggled(chosen, option.value, on === true))}
                            />
                            <FieldLabel htmlFor={`${id}-option-${option.value}`} className="font-normal">
                                {option.label}
                            </FieldLabel>
                        </Field>
                    ))}
                </div>
            )}
            <FieldError>{error}</FieldError>
        </FieldSet>
    );
}

export function RadioChoice({ id, value, label }: { id: string; value: string; label: string }) {
    return (
        <Field orientation="horizontal" className="w-auto">
            <RadioGroupItem id={id} value={value} />
            <FieldLabel htmlFor={id} className="font-normal">
                {label}
            </FieldLabel>
        </Field>
    );
}
