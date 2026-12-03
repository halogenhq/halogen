import { Suspense, type ComponentType, type ReactNode } from 'react';
import { useTranslator } from '@/lib/i18n';
import { registeredComponent } from '@/lib/registry';

type Props<P> = {
    /** The name that the host's asset module registers the component under. */
    name: string;
    props: P;
    /** What shows while a lazy component's chunk loads. */
    fallback?: ReactNode;
};

/**
 * The host's component registered as `name` (`lib/registry`), with `props`, or a notice when no asset module
 * registers it.
 */
export function HostComponent<P extends object>({ name, props, fallback = null }: Props<P>) {
    const Component = registeredComponent(name) as ComponentType<P> | undefined;
    if (!Component) return <UnknownComponent name={name} />;
    return (
        <Suspense fallback={fallback}>
            <Component {...props} />
        </Suspense>
    );
}

/** A component that no built-in renders and no asset module registers, such as a plugin's. */
export function UnknownComponent({ name }: { name: string }) {
    const t = useTranslator();
    return (
        <div role="alert" className="rounded-lg border border-dashed p-3 text-sm text-muted-foreground">
            {t('forms.unknown_component')} <code className="font-mono text-foreground">{name}</code>
        </div>
    );
}
