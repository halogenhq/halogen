import * as React from 'react';
import { Radio, RadioGroup as RadioGroupPrimitive } from '@ui-sdk/react/radio';
import { cn } from 'cn';

function RadioGroup({ className, ...props }: React.ComponentProps<typeof RadioGroupPrimitive>) {
    return <RadioGroupPrimitive className={cn('grid w-full gap-2', className)} {...props} />;
}

function RadioGroupItem({ className, ...props }: React.ComponentProps<typeof Radio>) {
    return (
        <Radio
            className={cn(
                'group/radio-group-item peer relative hit-area flex aspect-square size-3.5 shrink-0 rounded-full border border-input-border bg-input transition-colors duration-(--duration-fast) group-has-[:focus-visible]/field-label:outline-0 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring disabled:cursor-not-allowed disabled:opacity-50 aria-invalid:border-danger aria-invalid:aria-checked:border-primary data-checked:border-4 data-checked:border-primary',
                className,
            )}
            {...props}
        />
    );
}

export { RadioGroup, RadioGroupItem };
