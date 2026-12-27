import { timeRuns } from '@halogenhq/core/date-time';
import { TimeInput, TimeInputSegment } from '@ui-sdk/react/time-input';
import type { ComponentProps } from 'react';
import { InputGroup } from '@/components/ui/input-group';
import { cn } from '@/lib/cn';

// UI SDK's segmented time in the registry's input group, which draws the focus and the invalid ring of the controls in
// it. A segment is a 24 px target that holds two digits, and the day period, such as PM or CH, as wide as its text.
export function TimeBox({
    className,
    'aria-invalid': invalid,
    ...props
}: Omit<ComponentProps<typeof TimeInput>, 'render' | 'children'>) {
    return (
        <TimeInput
            {...props}
            aria-invalid={invalid}
            render={<InputGroup />}
            className={cn('w-fit min-w-28 shrink-0 px-2 text-sm tabular-nums pointer-coarse:text-base', className)}
        >
            {({ segments }) =>
                timeRuns(segments).map((run) => (
                    <span key={run.key} dir={run.dir} className="flex items-center">
                        {run.segments.map((segment) =>
                            segment.editable ? (
                                <TimeInputSegment
                                    key={segment.key}
                                    segment={segment}
                                    aria-invalid={invalid}
                                    // The slot whose focus and invalid state the group reads, in place of the segment's own.
                                    render={(input) => <input {...input} data-slot="input-group-control" />}
                                    className="min-h-6 min-w-6 rounded-sm bg-transparent text-center outline-none field-sizing-content focus:bg-accent focus:text-accent-foreground data-empty:text-muted-foreground"
                                />
                            ) : (
                                <TimeInputSegment key={segment.key} segment={segment} />
                            ),
                        )}
                    </span>
                ))
            }
        </TimeInput>
    );
}
