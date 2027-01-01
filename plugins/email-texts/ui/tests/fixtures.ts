export const props = {
    subjectSlot: 'halogen-email-subject',
    bodySlot: '<!--halogen-email-body-->',
    labels: {
        subject: 'Subject',
        width: 'Width of the preview',
        desktop: 'Desktop',
        phone: 'Phone',
        failed: "The preview can't be drawn.",
    },
};

export const tag = (name: string) => `<span data-type="mergeTag" data-id="${name}">{{ ${name} }}</span>`;

export const value = {
    frame: '<html lang="en"><head><style>p { margin: 0 }</style></head><body><h1>halogen-email-subject</h1><!--halogen-email-body--></body></html>',
    values: {
        first_name: { text: 'Ada & <Co>' },
        confirm_button: {
            html: '<table role="presentation"><tr><td><a href="https://example.com">Confirm</a></td></tr></table>',
        },
    },
    subject: 'Hi {{ first_name }}',
    body: `<p>Hi ${tag('first_name')},</p><p>${tag('confirm_button')}</p>`,
};

export function hostForm(values: Record<string, unknown>) {
    const listeners = new Set<() => void>();
    return {
        operation: 'edit',
        get: (name: string) => values[name],
        set: (name: string, value: unknown) => {
            values[name] = value;
            for (const listener of listeners) listener();
        },
        subscribe: (listener: () => void) => {
            listeners.add(listener);
            return () => listeners.delete(listener);
        },
        getSnapshot: () => values,
        listeners,
    };
}
