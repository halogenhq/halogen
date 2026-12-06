import * as React from 'react';
import { CheckboxIndicator, Checkbox as CheckboxPrimitive } from '@ui-sdk/react/checkbox';
import { cn } from 'cn';
import { CheckIcon, MinusIcon } from 'lucide-react';

function Checkbox({ className, ...props }: React.ComponentProps<typeof CheckboxPrimitive>) {
    return (
        <CheckboxPrimitive
            className={cn(
                'peer relative hit-area flex size-4 shrink-0 items-center justify-center rounded-sm border border-input-border bg-input transition-colors duration-(--duration-fast) group-has-disabled/field:opacity-50 group-has-[:focus-visible]/field-label:outline-0 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring disabled:cursor-not-allowed disabled:opacity-50 aria-invalid:border-danger aria-invalid:aria-checked:border-primary data-checked:border-primary data-checked:bg-primary data-checked:text-primary-foreground data-indeterminate:border-primary data-indeterminate:bg-primary data-indeterminate:text-primary-foreground',
                className,
            )}
            {...props}
        >
            <CheckboxIndicator className="grid place-content-center text-current transition-none [&>svg]:size-3 [&>svg]:stroke-3">
                {(state) => (state.indeterminate ? <MinusIcon /> : <CheckIcon />)}
            </CheckboxIndicator>
        </CheckboxPrimitive>
    );
}

export { Checkbox };
