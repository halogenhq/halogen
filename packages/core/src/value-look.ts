/** @module @internal */

// `@halogenhq/core/value-look`: how a column and an entry show each of their values.
import type { EntryComponent } from './components';
import type { FontWeight, IconColumn, IconSize, ImageColumn, TextColumn } from './contract.gen';

// How a text column or a text entry shows each of its values.
export type TextFormat = Pick<
    TextColumn,
    | 'avatar'
    | 'badge'
    | 'color'
    | 'colors'
    | 'labels'
    | 'nameOf'
    | 'format'
    | 'numeric'
    | 'phone'
    | 'prefix'
    | 'suffix'
    | 'limit'
    | 'words'
    | 'timezone'
    | 'dateStyle'
    | 'timeStyle'
> & {
    // The codes that `nameOf` names beside the value's, whose name one of them may share.
    codes?: string[];
    // Whether a link or a button holds the value, where a phone number can't be a link of its own.
    linked?: boolean;
    // The icon of the badge's value, which the badge holds.
    badgeIcon?: TextColumn['icon'];
};

export const FONT_WEIGHTS: Record<FontWeight, string> = {
    thin: 'font-thin',
    extralight: 'font-extralight',
    light: 'font-light',
    normal: 'font-normal',
    medium: 'font-medium',
    semibold: 'font-semibold',
    bold: 'font-bold',
    extrabold: 'font-extrabold',
    black: 'font-black',
};

export type ImageFormat = Pick<
    ImageColumn,
    | 'alt'
    | 'decorative'
    | 'circular'
    | 'size'
    | 'defaultUrl'
    | 'stacked'
    | 'limit'
    | 'imageWidth'
    | 'square'
    | 'ring'
    | 'overlap'
    | 'wrap'
>;

// An entry's `labelBooleans` names a boolean's yes or no as a label would.
export type IconFormat = Pick<
    IconColumn,
    | 'boolean'
    | 'trueIcon'
    | 'falseIcon'
    | 'trueColor'
    | 'falseColor'
    | 'icons'
    | 'colors'
    | 'labels'
    | 'iconOnly'
    | 'size'
> & { labelBooleans?: boolean };

// The contract's scale: 12, 16, 18, 20, 24 and 32 pixels.
export const ICON_SIZES: Record<IconSize, string> = {
    xs: 'size-3',
    sm: 'size-4',
    md: 'size-4.5',
    lg: 'size-5',
    xl: 'size-6',
    '2xl': 'size-8',
};

export function colorsOf(value: unknown): string[] {
    return (Array.isArray(value) ? value : [value]).filter(
        (color): color is string => typeof color === 'string' && color !== '',
    );
}

// A View page labels its fields as its entries, so that every label on it reads alike.
export const ENTRY_LABEL = 'text-xs font-medium text-muted-foreground';

export { entryOf } from './field-entry';

// A formatted text without a label reads as the card's own.
export function isArticle(component: EntryComponent): boolean {
    return component.component === 'TextEntry' && !!component.hiddenLabel && !!component.html;
}
