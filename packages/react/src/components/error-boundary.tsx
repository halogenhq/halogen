import { describeUpdate, PartLoadError, reportFailure, resetFailedParts } from '@halogenhq/core';
import { Component, use, type ReactNode } from 'react';
import { Button } from '@/components/patterns/button';
import { useTranslator } from '@/lib/i18n';
import { LocaleContext } from '@/lib/panel-context';
import { useIsPanelUpdated } from '@/lib/panel-update';

type Props = {
    children: ReactNode;
    fallback: (retry: () => void, error: unknown) => ReactNode;
    // The part draws again once it changes, as another page of the same component does.
    resetKey?: string;
    // The errors that go on to the boundary around this one.
    passes?: (error: unknown) => boolean;
};

type State = { failure: { error: unknown } | null; resetKey?: string };

// Keeps what a part throws as it draws in the part's place, where the user may try it again.
export class ErrorBoundary extends Component<Props, State> {
    override state: State = { failure: null, resetKey: this.props.resetKey };

    static getDerivedStateFromError(error: unknown): Partial<State> {
        return { failure: { error } };
    }

    static getDerivedStateFromProps({ resetKey }: Props, state: State): Partial<State> | null {
        return resetKey === state.resetKey ? null : { failure: null, resetKey };
    }

    override componentDidCatch(error: unknown) {
        if (!this.props.passes?.(error)) reportFailure(error);
    }

    retry = () => {
        resetFailedParts();
        this.setState({ failure: null });
    };

    override render() {
        const { children, fallback, passes } = this.props;
        const { failure } = this.state;
        if (!failure) return children;
        if (passes?.(failure.error)) throw failure.error;
        return fallback(this.retry, failure.error);
    }
}

// A part of a panel that the server has updated since the page loaded comes with a reload alone.
export function FailedNotice({ children, retry }: { children: ReactNode; retry: () => void }) {
    const t = useTranslator();
    const isUpdated = useIsPanelUpdated();
    return (
        <div
            role="alert"
            className="flex min-w-0 flex-wrap items-center gap-x-3 gap-y-2 rounded-lg border p-3 text-start text-sm text-muted-foreground"
        >
            <div className="min-w-0 wrap-anywhere">
                {isUpdated ? (
                    <>
                        <p>{t('errors.updated')}</p>
                        <p>{describeUpdate(t)}</p>
                    </>
                ) : (
                    children
                )}
            </div>
            <Button
                type="button"
                variant="outline"
                size="sm"
                onClick={isUpdated ? () => window.location.reload() : retry}
            >
                {t(isUpdated ? 'errors.actions.reload' : 'errors.actions.retry')}
            </Button>
        </div>
    );
}

// A part whose code didn't load. Any other error goes on to the page's boundary.
export function PartBoundary({ children, failed }: { children: ReactNode; failed?: ReactNode }) {
    return (
        <ErrorBoundary
            passes={(error) => !(error instanceof PartLoadError)}
            fallback={(retry) => (failed === undefined ? <PartFailed retry={retry} /> : failed)}
        >
            {children}
        </ErrorBoundary>
    );
}

export function PartFailed({ retry }: { retry: () => void }) {
    const t = use(LocaleContext)?.t;
    // A toast's place is outside the panel's messages.
    return t && <FailedNotice retry={retry}>{t('errors.descriptions.part_failed')}</FailedNotice>;
}
