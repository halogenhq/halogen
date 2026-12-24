<script module lang="ts">
    import { colorClass, type ActionSize, type ActionView, type Color } from '@halogenhq/core';
    import type { ButtonProps, ButtonSize, ButtonVariant } from '@/components/patterns/button';
    import { cn } from '@/lib/cn';

    export type ActionButtonProps = Omit<ButtonProps, 'color' | 'variant' | 'size'> &
        Pick<ButtonProps, 'children' | 'class' | 'pending'> & {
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

    type Drawn = {
        variant: ButtonVariant;
        size: ButtonSize;
        class?: string;
        'data-halogen-button': 'solid' | 'outline' | 'link' | 'icon' | 'badge';
        'data-halogen-color': Color | undefined;
    };

    const LABEL = { xs: 'xs', sm: 'sm', md: 'default', lg: 'lg' } as const;
    const ICON = { xs: 'icon-xs', sm: 'icon-sm', md: 'icon', lg: 'icon-lg' } as const;

    // The registry has a variant for the primary, danger and gray. The others fill its default button with their tone.
    function solid(color: Color): Pick<Drawn, 'variant' | 'class'> {
        if (color === 'primary') return { variant: 'default' };
        if (color === 'danger') return { variant: 'destructive' };
        if (color === 'gray') return { variant: 'secondary' };
        return { variant: 'default', class: colorClass(color, 'solid') };
    }

    // A link and an icon button are neutral ghost buttons unless the action gives them a color, which then colors their
    // text: color marks what means something, as danger does, rather than every row's action. A link reads in the size of the
    // text around it, such as its row's. A joined icon button keeps the group's neutral outline, since outlines in two
    // colours meet at its seam. A button in a line of text is the smallest one, whose hit area takes the pointer's target.
    function drawn(
        view: ActionView,
        actionSize: ActionSize,
        color: Color | undefined,
        outlined: boolean,
        { joined, inline, hint }: { joined: boolean; inline: boolean; hint: boolean },
    ): Drawn {
        const size = inline || hint ? 'xs' : actionSize;
        const hooks = { 'data-halogen-color': color };
        switch (view) {
            case 'button':
                if (color && !outlined)
                    return { ...solid(color), size: LABEL[size], 'data-halogen-button': 'solid', ...hooks };
                return {
                    variant: 'outline',
                    size: LABEL[size],
                    class: color && colorClass(color, 'outline'),
                    'data-halogen-button': 'outline',
                    ...hooks,
                };
            case 'link':
                return {
                    variant: hint ? 'link' : 'ghost',
                    size: LABEL[size],
                    class: cn('text-sm', hint && 'h-auto px-0', color && colorClass(color, 'text')),
                    'data-halogen-button': 'link',
                    ...hooks,
                };
            case 'iconButton':
                return {
                    variant: joined ? 'outline' : 'ghost',
                    size: ICON[size],
                    class: color && colorClass(color, 'text'),
                    'data-halogen-button': 'icon',
                    ...hooks,
                };
            case 'badge':
                return {
                    variant: outlined ? 'outline' : 'secondary',
                    size: 'xs',
                    class: cn('h-5 rounded-4xl', colorClass(color ?? 'gray', outlined ? 'outline' : 'subtle')),
                    'data-halogen-button': 'badge',
                    'data-halogen-color': color ?? 'gray',
                };
        }
    }
</script>

<script lang="ts">
    import { Button } from '@/components/patterns/button';
    import { useTranslator } from '@/lib/i18n';

    // An action's trigger as a button, as the panel draws every action that isn't a menu item: its view, size and schema
    // colour through the colour map's roles, its frozen CSS hooks, and its pending state worded in the panel's language.
    let {
        view = 'button',
        size = 'sm',
        color,
        outlined = false,
        joined = false,
        inline = false,
        hint = false,
        class: className,
        ...props
    }: ActionButtonProps = $props();
    const t = useTranslator();
    const style = $derived(drawn(view, size, color, outlined, { joined, inline, hint }));
</script>

<Button
    {...style}
    pendingAnnouncement={t('controls.pending')}
    {...props}
    class={cn('data-disabled:cursor-not-allowed data-disabled:opacity-50', style.class, className)}
/>
