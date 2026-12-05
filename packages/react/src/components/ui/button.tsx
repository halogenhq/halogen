import * as React from 'react';
import { Button as ButtonPrimitive } from '@ui-sdk/react/button';
import { cva, type VariantProps } from 'class-variance-authority';
import { cn } from 'cn';
import { useTranslator } from '@/lib/i18n';

// Heights come from the density tokens, which grow to 44 px on a coarse pointer; a smaller button keeps its size and
// takes a `--hit` hit area. A `color` gives a solid or outlined button one of the schema's colors.
const buttonVariants = cva(
    "group/button relative hit-area inline-flex shrink-0 items-center justify-center rounded-lg border border-transparent bg-clip-padding text-sm font-medium whitespace-nowrap transition-[color,background-color,border-color,box-shadow] duration-(--duration-fast) select-none focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring active:not-aria-[haspopup]:translate-y-px motion-reduce:active:translate-y-0 disabled:pointer-events-none disabled:opacity-50 aria-invalid:border-danger [&_svg]:pointer-events-none [&_svg]:shrink-0 [&_svg:not([class*='size-'])]:size-4",
    {
        variants: {
            variant: {
                default: 'bg-primary text-primary-foreground shadow-xs hover:bg-primary-hover',
                outline:
                    'border-border bg-card text-foreground shadow-xs hover:border-border-strong hover:bg-inset aria-expanded:bg-inset [&_svg]:text-muted-foreground',
                secondary:
                    'bg-secondary text-secondary-foreground hover:bg-[color-mix(in_oklch,var(--secondary),var(--foreground)_5%)] aria-expanded:bg-secondary',
                ghost: 'hover:bg-inset hover:text-foreground aria-expanded:bg-inset aria-expanded:text-foreground',
                destructive: 'bg-danger text-danger-foreground shadow-xs hover:bg-danger-hover',
                link: 'text-primary-text underline-offset-4 hover:underline',
            },
            color: {
                primary: '',
                success: '',
                warning: '',
                info: '',
                danger: '',
                gray: '',
            },
            size: {
                default:
                    'h-(--control-h) gap-1.5 px-3 has-data-[icon=inline-end]:pr-2.5 has-data-[icon=inline-start]:pl-2.5',
                xs: "h-6 gap-1 rounded-md px-2 text-xs has-data-[icon=inline-end]:pr-1.5 has-data-[icon=inline-start]:pl-1.5 [&_svg:not([class*='size-'])]:size-3",
                sm: "h-(--control-h-sm) gap-1 px-2.5 has-data-[icon=inline-end]:pr-2 has-data-[icon=inline-start]:pl-2 [&_svg:not([class*='size-'])]:size-3.5",
                lg: 'h-(--control-h-lg) gap-1.5 px-3 has-data-[icon=inline-end]:pr-2.5 has-data-[icon=inline-start]:pl-2.5',
                icon: 'size-(--control-h)',
                'icon-xs': "size-6 rounded-md [&_svg:not([class*='size-'])]:size-3",
                'icon-sm': 'size-(--control-h-sm)',
                'icon-lg': 'size-(--control-h-lg)',
            },
        },
        compoundVariants: [
            {
                variant: 'default',
                color: 'primary',
                className: 'bg-primary text-primary-foreground hover:bg-primary-hover',
            },
            {
                variant: 'default',
                color: 'success',
                className: 'bg-success text-success-foreground hover:bg-success-hover',
            },
            {
                variant: 'default',
                color: 'warning',
                className: 'bg-warning text-warning-foreground hover:bg-warning-hover',
            },
            { variant: 'default', color: 'info', className: 'bg-info text-info-foreground hover:bg-info-hover' },
            {
                variant: 'default',
                color: 'danger',
                className: 'bg-danger text-danger-foreground hover:bg-danger-hover',
            },
            { variant: 'default', color: 'gray', className: 'bg-gray text-gray-foreground hover:bg-gray-hover' },
            {
                variant: 'outline',
                color: 'primary',
                className:
                    'border-primary text-primary-text hover:border-primary hover:bg-primary-subtle [&_svg]:text-current',
            },
            {
                variant: 'outline',
                color: 'success',
                className:
                    'border-success text-success-text hover:border-success hover:bg-success-subtle [&_svg]:text-current',
            },
            {
                variant: 'outline',
                color: 'warning',
                className:
                    'border-warning text-warning-text hover:border-warning hover:bg-warning-subtle [&_svg]:text-current',
            },
            {
                variant: 'outline',
                color: 'info',
                className: 'border-info text-info-text hover:border-info hover:bg-info-subtle [&_svg]:text-current',
            },
            {
                variant: 'outline',
                color: 'danger',
                className:
                    'border-danger text-danger-text hover:border-danger hover:bg-danger-subtle [&_svg]:text-current',
            },
            {
                variant: 'outline',
                color: 'gray',
                className: 'border-gray text-gray-text hover:border-gray hover:bg-gray-subtle [&_svg]:text-current',
            },
        ],
        defaultVariants: {
            variant: 'default',
            size: 'default',
        },
    },
);

function Button({
    className,
    variant = 'default',
    size = 'default',
    color,
    ...props
}: Omit<React.ComponentProps<typeof ButtonPrimitive>, 'color'> & VariantProps<typeof buttonVariants>) {
    const t = useTranslator();
    return (
        <ButtonPrimitive
            pendingAnnouncement={t('controls.pending')}
            className={cn(buttonVariants({ variant, size, color, className }))}
            {...props}
        />
    );
}

export { Button, buttonVariants };
