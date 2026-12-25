// @vitest-environment jsdom
import { cleanup, render, screen } from '@testing-library/react';
import { useRef } from 'react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { useFocusFirstError } from '@/hooks/use-focus-first-error';

afterEach(cleanup);

function Form({ processing, errors }: { processing: boolean; errors: Record<string, string> }) {
    const root = useRef<HTMLDivElement>(null);
    useFocusFirstError(root, processing, Object.keys(errors).length > 0);
    return (
        <div ref={root}>
            <input aria-label="Title" aria-invalid={!!errors.title} />
            <input aria-label="Hidden" aria-invalid={!!errors.hidden} disabled />
            <input aria-label="Slug" aria-invalid={!!errors.slug} />
            <input aria-label="Body" aria-invalid={!!errors.body} />
        </div>
    );
}

describe('useFocusFirstError', () => {
    it('focuses the first invalid control that takes the focus once a submit fails', async () => {
        const { rerender } = render(<Form processing={false} errors={{}} />);
        rerender(<Form processing errors={{}} />);
        rerender(<Form processing={false} errors={{ hidden: 'Bad.', body: 'Bad.', slug: 'Bad.' }} />);
        await vi.waitFor(() => expect(document.activeElement).toBe(screen.getByLabelText('Slug')));
    });

    it('leaves the focus alone without a submit, or after one that succeeds', async () => {
        const { rerender } = render(<Form processing={false} errors={{}} />);
        rerender(<Form processing={false} errors={{ title: 'Bad.' }} />);
        expect(document.activeElement).toBe(document.body);

        rerender(<Form processing errors={{}} />);
        rerender(<Form processing={false} errors={{}} />);
        rerender(<Form processing={false} errors={{ title: 'Bad.' }} />);
        await Promise.resolve();
        expect(document.activeElement).toBe(document.body);
    });
});
