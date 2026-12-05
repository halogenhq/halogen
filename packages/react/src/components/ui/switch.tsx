import { Switch as SwitchPrimitive } from '@base-ui/react/switch';
import { cn } from 'cn';

function Switch({
    className,
    size = 'default',
    ...props
}: SwitchPrimitive.Root.Props & {
    size?: 'sm' | 'default';
}) {
    return (
        <SwitchPrimitive.Root
            data-slot="switch"
            data-size={size}
            className={cn(
                'peer group/switch relative hit-area inline-flex shrink-0 items-center rounded-full border border-transparent transition-colors duration-(--duration-base) ease-out outline-none group-has-[:focus-visible]/field-label:outline-0 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring aria-invalid:border-danger data-[size=default]:h-4.5 data-[size=default]:w-7.5 data-[size=sm]:h-3.5 data-[size=sm]:w-6 data-checked:bg-primary data-unchecked:bg-input-border data-disabled:cursor-not-allowed data-disabled:opacity-50',
                className,
            )}
            {...props}
        >
            <SwitchPrimitive.Thumb
                data-slot="switch-thumb"
                className="pointer-events-none block translate-x-px rounded-full bg-background shadow-xs dark:data-checked:bg-primary-foreground dark:data-unchecked:bg-foreground ring-0 transition-transform duration-(--duration-base) ease-out group-data-[size=default]/switch:size-3.5 group-data-[size=sm]/switch:size-2.5 group-data-[size=default]/switch:data-checked:translate-x-[0.8125rem] group-data-[size=sm]/switch:data-checked:translate-x-[0.6875rem] motion-reduce:transition-none"
            />
        </SwitchPrimitive.Root>
    );
}

export { Switch };
