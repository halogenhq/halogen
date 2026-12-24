import { Button, type ButtonProps } from '@/components/patterns/button';
import { cn } from '@/lib/cn';

// A button that opens a list, a tree or a grid of its own and shows what it holds, drawn as a select is.
export function SelectButton({ className, ...props }: ButtonProps) {
    return (
        <Button
            variant="outline"
            className={cn('w-full justify-between border-input bg-transparent font-normal', className)}
            {...props}
        />
    );
}
