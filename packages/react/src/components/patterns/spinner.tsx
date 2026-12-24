import type { ComponentProps } from 'react';
import { Spinner as RegistrySpinner } from '@/components/ui/spinner';

// What waits says so in its own words, in the panel's language, so the registry's status and its English name go.
export function Spinner(props: ComponentProps<typeof RegistrySpinner>) {
    return <RegistrySpinner role={undefined} aria-label={undefined} aria-hidden="true" {...props} />;
}
