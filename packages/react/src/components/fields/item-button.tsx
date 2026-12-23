import type { ReactNode } from 'react';
import { NameTip } from '@/components/patterns/tip';
import { Button, type ButtonSize } from '@/components/patterns/button';

// A button of a list's item. One that can't move it further keeps the focus, which a disabled one would drop.
export function ItemButton({
    label,
    disabled,
    size = 'sm',
    className,
    onClick,
    children,
}: {
    label: string;
    disabled?: boolean;
    size?: ButtonSize;
    className?: string;
    onClick: () => void;
    children: ReactNode;
}) {
    return (
        <NameTip
            name={label}
            render={
                <Button
                    type="button"
                    variant="ghost"
                    size={size}
                    iconOnly
                    disabled={disabled}
                    focusableWhenDisabled
                    className={className}
                    onClick={onClick}
                />
            }
        >
            {children}
        </NameTip>
    );
}
