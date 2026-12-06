import * as React from 'react';
import { Button as ButtonPrimitive } from '@ui-sdk/react/button';
import * as ToastPrimitive from '@ui-sdk/react/toast';
import { cn } from 'cn';

import { buttonVariants } from '@/components/ui/button';
import { XIcon } from 'lucide-react';

const createToaster = ToastPrimitive.createToaster;

// The toaster renders beside the page, outside the Inertia context that the panel's `Button` reads its messages from,
// so the toasts' buttons are UI SDK's own in the panel's button styles.
//
// The region sits on the side and at the alignment it is given, and its toasts stack away from that edge: `--sign` is
// -1 on the bottom, where they rise, and 1 on the top, where they drop.

function ToastRegion({ className, ...props }: React.ComponentProps<typeof ToastPrimitive.ToastRegion>) {
    return (
        <ToastPrimitive.ToastRegion
            className={cn(
                'group/toast-region pointer-events-none fixed inset-x-4 top-auto bottom-4 m-0 mx-auto w-auto max-w-[22.5rem] overflow-visible border-0 bg-transparent p-0 outline-none sm:mx-0 sm:w-full',
                'data-[side=top]:top-4 data-[side=top]:bottom-auto',
                'sm:data-[align=end]:start-auto sm:data-[align=start]:end-auto sm:data-[align=center]:mx-auto',
                className,
            )}
            {...props}
        />
    );
}

function Toast({ className, ...props }: React.ComponentProps<typeof ToastPrimitive.Toast>) {
    return (
        <ToastPrimitive.Toast
            className={cn(
                'group/toast pointer-events-auto absolute end-0 bottom-0 z-[calc(1000-var(--toast-index))] w-full origin-bottom rounded-xl border bg-popover text-popover-foreground shadow-lg will-change-transform select-none focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring',
                '[--sign:-1] group-data-[side=top]/toast-region:top-0 group-data-[side=top]/toast-region:bottom-auto group-data-[side=top]/toast-region:origin-top group-data-[side=top]/toast-region:[--sign:1]',
                '[--gap:0.75rem] [--height:var(--toast-front-height,var(--toast-height))] [--offset-y:calc(var(--sign)*(var(--toast-offset,0px)+var(--toast-index)*var(--gap))+var(--toast-swipe-y,0px))] [--peek:0.75rem] [--scale:calc(max(0,1-(var(--toast-index)*0.1)))] [--shrink:calc(1-var(--scale))]',
                'h-(--height) [transform:translateX(var(--toast-swipe-x,0px))_translateY(calc(var(--toast-swipe-y,0px)+var(--sign)*(var(--toast-index)*var(--peek)+var(--shrink)*var(--height))))_scale(var(--scale))] [transition:transform_500ms_cubic-bezier(0.22,1,0.36,1),opacity_500ms,height_150ms] data-swiping:transition-none',
                'motion-reduce:[transition:opacity_var(--duration-fast)] motion-reduce:data-starting-style:opacity-0 motion-reduce:data-ending-style:opacity-0',
                "after:absolute after:top-full after:start-0 after:h-[calc(var(--gap)+1px)] after:w-full after:content-[''] group-data-[side=top]/toast-region:after:top-auto group-data-[side=top]/toast-region:after:bottom-full",
                'data-expanded:h-(--toast-height) data-expanded:[transform:translateX(var(--toast-swipe-x,0px))_translateY(var(--offset-y))]',
                'data-starting-style:[transform:translateY(calc(-150%*var(--sign)))]',
                '[&[data-ending-style]:not([data-swipe-direction])]:[transform:translateY(calc(-150%*var(--sign)))]',
                'data-ending-style:data-[swipe-direction=down]:[transform:translateY(calc(var(--toast-swipe-y,0px)+150%))]',
                'data-ending-style:data-[swipe-direction=left]:[transform:translateX(calc(var(--toast-swipe-x,0px)-150%))_translateY(var(--offset-y))]',
                'data-ending-style:data-[swipe-direction=right]:[transform:translateX(calc(var(--toast-swipe-x,0px)+150%))_translateY(var(--offset-y))]',
                'data-ending-style:data-[swipe-direction=up]:[transform:translateY(calc(var(--toast-swipe-y,0px)-150%))]',
                'data-expanded:data-ending-style:data-[swipe-direction=down]:[transform:translateY(calc(var(--toast-swipe-y,0px)+150%))]',
                'data-expanded:data-ending-style:data-[swipe-direction=left]:[transform:translateX(calc(var(--toast-swipe-x,0px)-150%))_translateY(var(--offset-y))]',
                'data-expanded:data-ending-style:data-[swipe-direction=right]:[transform:translateX(calc(var(--toast-swipe-x,0px)+150%))_translateY(var(--offset-y))]',
                'data-expanded:data-ending-style:data-[swipe-direction=up]:[transform:translateY(calc(var(--toast-swipe-y,0px)-150%))]',
                className,
            )}
            {...props}
        />
    );
}

function ToastContent({ className, ...props }: React.ComponentProps<'div'>) {
    return (
        <div
            data-slot="toast-content"
            className={cn(
                'flex h-full items-center gap-3 overflow-hidden p-4 transition-opacity duration-250 ease-[cubic-bezier(0.22,1,0.36,1)] group-not-data-front/toast:opacity-0 group-data-expanded/toast:opacity-100',
                className,
            )}
            {...props}
        />
    );
}

function ToastTitle({ className, ...props }: React.ComponentProps<typeof ToastPrimitive.ToastTitle>) {
    return <ToastPrimitive.ToastTitle className={cn('text-sm font-medium', className)} {...props} />;
}

function ToastDescription({ className, ...props }: React.ComponentProps<typeof ToastPrimitive.ToastDescription>) {
    return <ToastPrimitive.ToastDescription className={cn('text-sm text-muted-foreground', className)} {...props} />;
}

function ToastAction({
    className,
    render = <ButtonPrimitive className={buttonVariants({ variant: 'outline', size: 'sm' })} />,
    ...props
}: React.ComponentProps<typeof ToastPrimitive.ToastAction>) {
    return <ToastPrimitive.ToastAction render={render} className={cn('shrink-0', className)} {...props} />;
}

function ToastClose({
    className,
    children,
    render = <ButtonPrimitive className={buttonVariants({ variant: 'ghost', size: 'icon-sm' })} />,
    ...props
}: React.ComponentProps<typeof ToastPrimitive.ToastClose>) {
    return (
        <ToastPrimitive.ToastClose
            render={render}
            className={cn('shrink-0 text-muted-foreground hover:text-foreground', className)}
            {...props}
        >
            {children ?? <XIcon aria-hidden="true" />}
        </ToastPrimitive.ToastClose>
    );
}

export { Toast, ToastAction, ToastClose, ToastContent, ToastDescription, ToastRegion, ToastTitle, createToaster };
