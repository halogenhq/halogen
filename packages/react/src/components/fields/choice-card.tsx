import { descriptionId, titleId, type Icon as IconName, type SelectOption } from '@halogenhq/core';
import type { ReactNode } from 'react';
import { Icon } from '@/components/icon';
import { Field, FieldContent, FieldDescription, FieldLabel, FieldTitle } from '@/components/ui/field';
import { cn } from '@/lib/cn';

type Props = {
    id: string;
    option: SelectOption;
    description?: string;
    icon?: IconName;
    unavailable: boolean;
    className?: string;
    children: ReactNode;
};

// An option as a card, which shadcn calls a choice card: all of it chooses the option. Its title alone names the control,
// which takes `aria-labelledby`, and the description describes it.
export function ChoiceCard({ id, option, description, icon, unavailable, className, children }: Props) {
    return (
        <FieldLabel htmlFor={id} className={cn('pointer-coarse:*:data-[slot=field]:py-3', className)}>
            <Field orientation="horizontal" data-disabled={unavailable || undefined}>
                {icon && (
                    <Icon
                        name={icon}
                        aria-hidden="true"
                        className="mt-0.5 size-4 shrink-0 text-muted-foreground group-data-[disabled=true]/field:opacity-50"
                    />
                )}
                <FieldContent className="wrap-anywhere">
                    <FieldTitle id={titleId(id)}>{option.label}</FieldTitle>
                    {description && <FieldDescription id={descriptionId(id)}>{description}</FieldDescription>}
                </FieldContent>
                {children}
            </Field>
        </FieldLabel>
    );
}
