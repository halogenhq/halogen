import type { LucideProps } from 'lucide-react';
import { lazy, Suspense } from 'react';
import type { Icon as IconName } from '@/types';

// Loaded on first use, since `DynamicIcon` brings the map of every icon to its chunk.
const DynamicIcon = lazy(() => import('lucide-react/dynamic').then((module) => ({ default: module.DynamicIcon })));

/** Holds the icon's place while its chunk loads, sized like the icon by the same styles. */
function Placeholder() {
    return <svg aria-hidden="true" width={24} height={24} />;
}

/** A lucide icon by the name the schema gives, loaded in its own chunk the first time a page shows it. */
export function Icon({ name, ...props }: LucideProps & { name: IconName }) {
    return (
        <Suspense fallback={<Placeholder />}>
            <DynamicIcon name={name} fallback={Placeholder} {...props} />
        </Suspense>
    );
}
