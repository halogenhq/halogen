import type { SparklineEntry } from '@halogenhq/core';
import { SparklineFigure } from '@/components/columns/sparkline-column';

export function SparklineEntryContent({ component, value }: { component: SparklineEntry; value: unknown }) {
    return (
        <div className="flex text-sm text-foreground">
            <SparklineFigure
                value={value}
                color={component.color}
                placeholder={component.placeholder}
                className="w-48"
            />
        </div>
    );
}
