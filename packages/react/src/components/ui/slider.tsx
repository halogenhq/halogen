import { SliderControl, SliderIndicator, Slider as SliderRoot, SliderThumb, SliderTrack } from '@ui-sdk/react/slider';
import { cn } from 'cn';
import * as React from 'react';

/**
 * A slider with a thumb for each of its values, which `thumbs` names, as the thumbs' range inputs take no label of
 * their own: one name for a single value, or one for each end of a range. `children`, such as a label and the value,
 * come before the track.
 */
function Slider({
    className,
    children,
    thumbs,
    'aria-describedby': describedBy,
    'aria-invalid': invalid,
    ...props
}: Omit<React.ComponentProps<typeof SliderRoot>, 'children'> & {
    children?: React.ReactNode;
    thumbs: string[];
    'aria-describedby'?: string;
    'aria-invalid'?: boolean;
}) {
    return (
        <SliderRoot className={cn('data-horizontal:w-full data-vertical:h-full', className)} {...props}>
            {children}
            <SliderControl className="relative flex w-full touch-none items-center py-2 select-none data-disabled:opacity-50 data-vertical:h-full data-vertical:min-h-40 data-vertical:w-auto data-vertical:flex-col">
                <SliderTrack className="relative grow overflow-hidden rounded-full bg-muted select-none data-horizontal:h-1 data-horizontal:w-full data-vertical:h-full data-vertical:w-1">
                    <SliderIndicator className="bg-primary select-none data-horizontal:h-full data-vertical:w-full" />
                </SliderTrack>
                {thumbs.map((label, index) => (
                    <SliderThumb
                        key={index}
                        index={index}
                        aria-label={label}
                        aria-describedby={describedBy}
                        data-invalid={invalid || undefined}
                        className="relative block size-4 shrink-0 rounded-full border border-ring bg-background ring-ring/50 transition-[color,box-shadow] select-none after:absolute after:-inset-1 hover:ring-3 focus-visible:ring-3 focus-visible:outline-hidden active:ring-3 data-disabled:pointer-events-none data-invalid:border-danger pointer-coarse:after:-inset-3.5"
                    />
                ))}
            </SliderControl>
        </SliderRoot>
    );
}

export { Slider };
