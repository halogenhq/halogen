import { type ActionSize, type ActionView, type Color } from '@halogenhq/core';
import { actionButtonLook } from '@halogenhq/core/action-items';
import { Button, type ButtonProps } from '@/components/patterns/button';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

export type ActionButtonProps = Omit<ButtonProps, 'color' | 'variant' | 'size'> & {
    // How the action shows: a button, a link, its icon alone or a badge.
    view?: ActionView;
    size?: ActionSize;
    // The schema colour, which fills a button and colours the text of the other views.
    color?: Color;
    // Whether a coloured button keeps the neutral surface and draws its colour as an outline.
    outlined?: boolean;
    // Whether it is one of a joined group's buttons, whose seams take the group's neutral outline.
    joined?: boolean;
    // Whether it sits in a line of text, as a record's card or an entry's suffix, whose height it keeps.
    inline?: boolean;
    // Whether it sits in a field's hint, whose line of text a link joins as a link.
    hint?: boolean;
};

// An action's trigger as a button, as the panel draws every action that isn't a menu item: its view, size and schema
// colour through the colour map's roles, its frozen CSS hooks, and its pending state worded in the panel's language.
export function ActionButton({
    view = 'button',
    size = 'sm',
    color,
    outlined = false,
    joined,
    inline,
    hint,
    className,
    ...props
}: ActionButtonProps) {
    const t = useTranslator();
    const { class: look, ...style } = actionButtonLook(view, size, color, outlined, { joined, inline, hint });
    return (
        <Button
            {...style}
            pendingAnnouncement={t('controls.pending')}
            {...props}
            className={cn('data-disabled:cursor-not-allowed data-disabled:opacity-50', look, className)}
        />
    );
}
