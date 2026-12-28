import { cn } from './cn';
import { colorClass } from './color-map';
import type { ActionSize, ActionView, Color } from './contract.gen';

// The registry's names of a button's variant and size, which the three renderers share.
export type ActionButtonLook = {
    variant: 'default' | 'destructive' | 'secondary' | 'outline' | 'ghost' | 'link';
    size: (typeof LABEL)[ActionSize] | (typeof ICON)[ActionSize];
    class?: string;
    'data-halogen-button': 'solid' | 'outline' | 'link' | 'icon' | 'badge';
    'data-halogen-color': Color | undefined;
};

const LABEL = { xs: 'xs', sm: 'sm', md: 'default', lg: 'lg' } as const;
const ICON = { xs: 'icon-xs', sm: 'icon-sm', md: 'icon', lg: 'icon-lg' } as const;

// The registry has a variant for the primary, danger and gray. The others fill its default button with their tone.
function solid(color: Color): Pick<ActionButtonLook, 'variant' | 'class'> {
    if (color === 'primary') return { variant: 'default' };
    if (color === 'danger') return { variant: 'destructive' };
    if (color === 'gray') return { variant: 'secondary' };
    return { variant: 'default', class: colorClass(color, 'solid') };
}

// A link and an icon button are neutral ghost buttons unless the action gives them a color, which then colors their
// text: color marks what means something, as danger does, rather than every row's action. A link reads in the size of the
// text around it, such as its row's. A joined icon button keeps the group's neutral outline, since outlines in two
// colours meet at its seam. A button in a line of text is the smallest one, whose hit area takes the pointer's target.
export function actionButtonLook(
    view: ActionView,
    actionSize: ActionSize,
    color: Color | undefined,
    outlined: boolean,
    { joined, inline, hint }: { joined?: boolean; inline?: boolean; hint?: boolean },
): ActionButtonLook {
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
