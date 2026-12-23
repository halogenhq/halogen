import type { ReactNode } from 'react';

// The card of a form that shares its page with others, with the form's own buttons in its footer.
export function FormCard({ footer, children }: { footer: ReactNode; children: ReactNode }) {
    return (
        <div className="form-card">
            {children}
            <div data-slot="form-card-footer">{footer}</div>
        </div>
    );
}
