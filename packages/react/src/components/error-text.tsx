import type { ErrorPart } from '@halogenhq/core/error-page';
import { Fragment } from 'react';

export function ErrorText({ parts }: { parts: ErrorPart[] }) {
    return parts.map(({ text, isCode }) =>
        isCode ? (
            <code key={text} className="font-mono wrap-anywhere">
                {text}
            </code>
        ) : (
            <Fragment key={text}>{text}</Fragment>
        ),
    );
}
